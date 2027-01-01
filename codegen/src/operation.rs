use heck::ToSnakeCase;
use heck::ToUpperCamelCase;
use oas3::{Spec as OpenAPI, spec as openapiv3};
use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;

struct OperationResponse {
    return_type: TokenStream,
    response_handling: TokenStream,
    error_type: TokenStream,
    error_definition: Option<TokenStream>,
}

struct ErrorGeneration {
    match_arms: Vec<TokenStream>,
    body_type: TokenStream,
    body_definition: Option<TokenStream>,
}

#[derive(Clone)]
enum BodyKind {
    Schema(Ident),
    Unknown,
    Empty,
}

struct ErrorEntry {
    status_code: u16,
    status_const: TokenStream,
    body_kind: BodyKind,
}

pub struct GeneratedClientMethods {
    pub methods: Vec<TokenStream>,
    pub extra_items: Vec<TokenStream>,
}

struct GeneratedOperation {
    method: TokenStream,
    extra_items: Vec<TokenStream>,
}

/// Produces client method implementations for all operations labeled with the supplied tag.
pub fn generate_client_methods(
    spec: &OpenAPI,
    tag: &str,
) -> Result<GeneratedClientMethods, String> {
    let mut symbols = crate::symbol::SymbolRegistry::new(tag.to_snake_case());
    generate_client_methods_with_registry(spec, tag, &mut symbols)
}

pub(crate) fn generate_client_methods_with_registry(
    spec: &OpenAPI,
    tag: &str,
    symbols: &mut crate::symbol::SymbolRegistry,
) -> Result<GeneratedClientMethods, String> {
    let mut methods = Vec::new();
    let mut extra_items = Vec::new();

    for tagged_operation in crate::collect_tagged_operations(spec, tag) {
        let generated = generate_operation_method(
            spec,
            tagged_operation.path,
            tagged_operation.http_method,
            tagged_operation.operation,
            tagged_operation.path_parameters,
            symbols,
        )?;
        methods.push(generated.method);
        extra_items.extend(generated.extra_items);
    }

    Ok(GeneratedClientMethods {
        methods,
        extra_items,
    })
}

/// Generates a concrete client method for the provided HTTP operation and path.
fn generate_operation_method(
    spec: &OpenAPI,
    path: &str,
    http_method: &str,
    operation: &openapiv3::Operation,
    path_parameters: &[openapiv3::ObjectOrReference<openapiv3::Parameter>],
    symbols: &mut crate::symbol::SymbolRegistry,
) -> Result<GeneratedOperation, String> {
    let operation_id = operation
        .operation_id
        .as_ref()
        .ok_or_else(|| "Operation missing operation_id".to_string())?;
    let operation_name = crate::operation_name(operation);
    let operation_origin = format!(
        "operation `{operation_name}` ({http_method} {path}, operationId `{operation_id}`)"
    );
    let method_name = operation_name.to_snake_case();

    let method_ident = Ident::new(&method_name, Span::call_site());

    // Collect path parameters from both path-level and operation-level
    let mut path_params = Vec::new();
    let mut path_param_names = Vec::new();

    // Process path-level parameters first
    for param_ref in path_parameters {
        let param = match param_ref {
            openapiv3::ObjectOrReference::Object(p) => p,
            openapiv3::ObjectOrReference::Ref { .. } => continue,
        };

        if param.location == openapiv3::ParameterIn::Path && param.required.unwrap_or(false) {
            let param_name = param.name.to_snake_case();
            let param_ident = crate::schema::make_rust_field_ident(&param_name);

            path_params.push(quote! { #param_ident: impl AsRef<str> });
            path_param_names.push((param.name.clone(), param_ident));
        }
    }

    // Then process operation-level parameters
    for param_ref in &operation.parameters {
        let param = match param_ref {
            openapiv3::ObjectOrReference::Object(p) => p,
            openapiv3::ObjectOrReference::Ref { .. } => continue,
        };

        if param.location == openapiv3::ParameterIn::Path && param.required.unwrap_or(false) {
            let param_name = param.name.to_snake_case();
            let param_ident = crate::schema::make_rust_field_ident(&param_name);

            path_params.push(quote! { #param_ident: impl AsRef<str> });
            path_param_names.push((param.name.clone(), param_ident));
        }
    }

    // Handle request body parameter
    let (body_param, has_optional_body, has_body) =
        if let Some(request_body_ref) = &operation.request_body {
            let request_body = crate::body::resolve_request_body(spec, request_body_ref)?;

            if crate::body::request_body_schema(request_body).is_some() {
                let body_type = crate::body::operation_request_type_ident(&operation_name);
                let body_param = if request_body.required.unwrap_or(false) {
                    quote! { body: #body_type }
                } else {
                    quote! { body: Option<#body_type> }
                };

                (
                    Some(body_param),
                    !request_body.required.unwrap_or(false),
                    true,
                )
            } else {
                (None, false, false)
            }
        } else {
            (None, false, false)
        };

    // Collect query parameters
    let mut query_params = Vec::new();

    for param_ref in &operation.parameters {
        let param = match param_ref {
            openapiv3::ObjectOrReference::Object(p) => p,
            openapiv3::ObjectOrReference::Ref { .. } => continue,
        };

        if param.location == openapiv3::ParameterIn::Query {
            query_params.push(param.clone());
        }
    }

    // Add body parameter after path parameters
    if let Some(body_param) = body_param {
        path_params.push(body_param);
    }

    // Add query params parameter if there are query parameters
    let has_query_params = !query_params.is_empty();
    if has_query_params {
        let params_type_name = format!("{}Params", operation_name.to_upper_camel_case());
        let params_type = Ident::new(&params_type_name, Span::call_site());
        path_params.push(quote! { params: #params_type });
    }

    // Build the path with parameter substitution using format!
    let path_construction = if path_param_names.is_empty() {
        quote! {
            let path = #path;
        }
    } else {
        // Convert path template to format string and collect arguments
        let mut format_str = path.to_string();
        let mut format_args = Vec::new();

        for (original_name, param_ident) in &path_param_names {
            let placeholder = format!("{{{}}}", original_name);
            format_str = format_str.replace(&placeholder, "{}");
            format_args.push(quote! { #param_ident.as_ref() });
        }

        quote! {
            let path = format!(#format_str, #(#format_args),*);
        }
    };

    // Generate HTTP method call
    let http_method_ident = Ident::new(http_method, Span::call_site());

    // Determine response type and error handling
    let OperationResponse {
        return_type,
        response_handling,
        error_type,
        error_definition,
    } = generate_response_handling(&operation_name, &operation_origin, operation, spec, symbols)?;

    let doc_comment = build_operation_doc_comment(operation);

    // Build query parameter additions
    let query_additions = if has_query_params {
        let mut query_field_additions = Vec::new();
        for query_param in &query_params {
            let field_name =
                crate::schema::make_rust_field_ident(&query_param.name.to_snake_case());
            let param_name = &query_param.name;

            if query_param.required.unwrap_or(false) {
                query_field_additions.push(quote! {
                    request = request.query(&[(#param_name, &params.#field_name)]);
                });
            } else {
                query_field_additions.push(quote! {
                    if let Some(ref value) = params.#field_name {
                        request = request.query(&[(#param_name, value)]);
                    }
                });
            }
        }
        quote! { #(#query_field_additions)* }
    } else {
        quote! {}
    };

    // Build the request with or without body
    let request_send = if has_body {
        if has_optional_body {
            // Optional body - use a let mut and conditionally add json
            quote! {
                let mut request = self.client.http_client().#http_method_ident(&url)
                    .header("User-Agent", crate::version::user_agent())
                    .timeout(self.client.timeout());
                if let Some(authorization) = self.client.authorization() {
                    request = request.header("Authorization", format!("Bearer {}", authorization));
                }
                for (header_name, header_value) in self.client.runtime_headers() {
                    request = request.header(*header_name, header_value);
                }
                #query_additions
                if let Some(body) = body {
                    request = request.json(&body);
                }
                let response = request.send().await?;
            }
        } else {
            // Required body
            quote! {
                let mut request = self.client.http_client()
                    .#http_method_ident(&url)
                    .header("User-Agent", crate::version::user_agent())
                    .timeout(self.client.timeout())
                    .json(&body);
                if let Some(authorization) = self.client.authorization() {
                    request = request.header("Authorization", format!("Bearer {}", authorization));
                }
                for (header_name, header_value) in self.client.runtime_headers() {
                    request = request.header(*header_name, header_value);
                }
                #query_additions
                let response = request.send().await?;
            }
        }
    } else {
        // No body
        quote! {
            let mut request = self.client.http_client()
                .#http_method_ident(&url)
                .header("User-Agent", crate::version::user_agent())
                .timeout(self.client.timeout());
            if let Some(authorization) = self.client.authorization() {
                request = request.header("Authorization", format!("Bearer {}", authorization));
            }
            for (header_name, header_value) in self.client.runtime_headers() {
                request = request.header(*header_name, header_value);
            }
            #query_additions
            let response = request.send().await?;
        }
    };

    let method_tokens = quote! {
        #doc_comment
        pub async fn #method_ident(&self, #(#path_params),*) -> crate::error::SdkResult<#return_type, #error_type> {
            #path_construction
            let url = format!("{}{}", self.client.base_url(), path);
            #request_send
            self.client.report_deprecation(#operation_id, response.headers());
            #response_handling
        }
    };

    let mut extra_items = Vec::new();
    if let Some(definition) = error_definition {
        extra_items.push(definition);
    }

    Ok(GeneratedOperation {
        method: method_tokens,
        extra_items,
    })
}

/// Builds response handling logic and determines the method's return type.
fn generate_response_handling(
    operation_name: &str,
    operation_origin: &str,
    operation: &openapiv3::Operation,
    spec: &OpenAPI,
    symbols: &mut crate::symbol::SymbolRegistry,
) -> Result<OperationResponse, String> {
    use heck::ToUpperCamelCase;

    let mut success_responses = Vec::new();
    let mut error_responses = Vec::new();

    for (status_code, response_ref) in operation.responses.iter().flatten() {
        if let Ok(code) = status_code.parse::<u16>() {
            if (200..300).contains(&code) {
                success_responses.push((code, response_ref));
            } else if code >= 400 {
                error_responses.push((code, response_ref));
            }
        }
    }

    success_responses.sort_by_key(|(code, _)| *code);
    error_responses.sort_by_key(|(code, _)| *code);

    let return_type = if success_responses.is_empty() {
        quote! { () }
    } else if success_responses.len() == 1 {
        let (_, response_ref) = success_responses[0];
        get_response_type_for_single(operation_name, response_ref)?
    } else {
        let response_type_name = format!("{}Response", operation_name.to_upper_camel_case());
        let response_type = Ident::new(&response_type_name, Span::call_site());
        quote! { #response_type }
    };

    let error_generation = generate_error_handling(
        operation_name,
        operation_origin,
        &error_responses,
        spec,
        symbols,
    )?;

    let response_handling = if success_responses.is_empty() {
        generate_no_success_response_handling(&error_generation)?
    } else if success_responses.len() == 1 {
        generate_single_response_handling(operation_name, &success_responses[0], &error_generation)?
    } else {
        generate_multi_response_handling(operation_name, &success_responses, &error_generation)?
    };

    Ok(OperationResponse {
        return_type,
        response_handling,
        error_type: error_generation.body_type,
        error_definition: error_generation.body_definition,
    })
}

/// Determines the concrete return type for a single successful response variant.
fn get_response_type_for_single(
    operation_name: &str,
    response_ref: &openapiv3::ObjectOrReference<openapiv3::Response>,
) -> Result<TokenStream, String> {
    use heck::ToUpperCamelCase;

    match response_ref {
        openapiv3::ObjectOrReference::Ref {
            ref_path: reference,
            ..
        } => {
            // Referenced response - extract schema name
            let schema_name = reference
                .strip_prefix("#/components/responses/")
                .or_else(|| reference.strip_prefix("#/components/schemas/"))
                .ok_or_else(|| format!("Invalid response reference: {}", reference))?;
            let type_ident = Ident::new(schema_name, Span::call_site());
            Ok(quote! { #type_ident })
        }
        openapiv3::ObjectOrReference::Object(response) => {
            // Check if response has content with a schema
            if let Some(media_type) = crate::preferred_response_media_type(&response.content) {
                if let Some(schema_ref) = media_type
                    .schema
                    .as_ref()
                    .and_then(crate::oas::schema_object)
                {
                    match schema_ref {
                        openapiv3::ObjectOrReference::Ref {
                            ref_path: reference,
                            ..
                        } => {
                            // Schema reference - use that
                            let schema_name =
                                reference.strip_prefix("#/components/schemas/").ok_or_else(
                                    || format!("Invalid schema reference: {}", reference),
                                )?;
                            let type_ident = Ident::new(schema_name, Span::call_site());
                            Ok(quote! { #type_ident })
                        }
                        openapiv3::ObjectOrReference::Object(_) => {
                            // Inline schema - use generated Response type
                            let response_type_name =
                                format!("{}Response", operation_name.to_upper_camel_case());
                            let response_type = Ident::new(&response_type_name, Span::call_site());
                            Ok(quote! { #response_type })
                        }
                    }
                } else {
                    // No schema - return unit
                    Ok(quote! { () })
                }
            } else {
                // No content - return unit
                Ok(quote! { () })
            }
        }
    }
}

fn build_operation_doc_comment(operation: &openapiv3::Operation) -> Option<TokenStream> {
    let mut lines = Vec::new();

    match (&operation.summary, &operation.description) {
        (Some(summary), Some(description)) if summary != description => {
            lines.extend(summary.trim().lines().map(|line| line.trim().to_string()));
            lines.push(String::new());
            lines.extend(
                description
                    .trim()
                    .lines()
                    .map(|line| line.trim().to_string()),
            );
        }
        (Some(summary), _) => {
            lines.extend(summary.trim().lines().map(|line| line.trim().to_string()));
        }
        (None, Some(description)) => {
            lines.extend(
                description
                    .trim()
                    .lines()
                    .map(|line| line.trim().to_string()),
            );
        }
        (None, None) => {}
    }

    if let Some(notice) = deprecation_doc(operation) {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        lines.extend(notice.lines().map(str::to_owned));
    }

    let mut response_lines = Vec::new();
    for (status_code, response_ref) in operation.responses.iter().flatten() {
        let Ok(code) = status_code.parse::<u16>() else {
            continue;
        };
        let response = match response_ref {
            openapiv3::ObjectOrReference::Object(response) => response,
            openapiv3::ObjectOrReference::Ref { .. } => continue,
        };
        let description = response.description.as_deref().unwrap_or_default().trim();
        if description.is_empty() {
            continue;
        }
        response_lines.extend(format_response_doc_lines(code, description));
    }

    if !response_lines.is_empty() {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        lines.push("Responses:".to_string());
        lines.extend(response_lines);
    }

    if lines.is_empty() {
        None
    } else {
        Some(crate::schema::generate_doc_comment_from_lines(lines))
    }
}

fn deprecation_doc(operation: &openapiv3::Operation) -> Option<String> {
    let field = |key| crate::oas::deprecation_field(&operation.extensions, key);
    let mut parts = Vec::new();
    if operation.deprecated == Some(true) {
        parts.push("**Deprecated.**".to_owned());
    }
    if let Some(description) = field("description") {
        parts.push(description.to_owned());
    }
    if let Some(date) = field("date") {
        parts.push(format!("Deprecation on {date}."));
    }
    if let Some(sunset) = field("sunset") {
        parts.push(format!("Sunset on {sunset}."));
    }
    if let Some(successor) = field("successor-version") {
        parts.push(format!("Use `{successor}` instead."));
    }
    if let Some(url) = field("documentation") {
        parts.push(format!("[Documentation]({url})"));
    }
    (!parts.is_empty()).then(|| parts.join(" "))
}

fn format_response_doc_lines(code: u16, description: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut description_lines = description
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty());

    let Some(first_line) = description_lines.next() else {
        return lines;
    };

    lines.extend(wrap_doc_line(&format!("- {}: ", code), first_line));

    for line in description_lines {
        lines.extend(wrap_doc_line("  ", line));
    }

    lines
}

fn wrap_doc_line(prefix: &str, line: &str) -> Vec<String> {
    const MAX_DOC_LINE_LEN: usize = 88;

    let continuation_prefix = "  ";
    let mut wrapped = Vec::new();
    let mut current = prefix.to_string();
    let mut current_prefix_len = prefix.len();

    for word in line.split_whitespace() {
        let separator_len = usize::from(current.len() > current_prefix_len);
        if current.len() + separator_len + word.len() > MAX_DOC_LINE_LEN
            && current.len() > current_prefix_len
        {
            wrapped.push(current);
            current = continuation_prefix.to_string();
            current_prefix_len = continuation_prefix.len();
        }

        if current.len() > current_prefix_len {
            current.push(' ');
        }
        current.push_str(word);
    }

    if current.len() > current_prefix_len || wrapped.is_empty() {
        wrapped.push(current);
    }

    wrapped
}

/// Converts a numeric status code to an equivalent `reqwest::StatusCode` token when available.
fn status_code_to_constant(status: u16) -> TokenStream {
    match status {
        200 => quote! { reqwest::StatusCode::OK },
        201 => quote! { reqwest::StatusCode::CREATED },
        202 => quote! { reqwest::StatusCode::ACCEPTED },
        203 => quote! { reqwest::StatusCode::NON_AUTHORITATIVE_INFORMATION },
        204 => quote! { reqwest::StatusCode::NO_CONTENT },
        205 => quote! { reqwest::StatusCode::RESET_CONTENT },
        206 => quote! { reqwest::StatusCode::PARTIAL_CONTENT },
        207 => quote! { reqwest::StatusCode::MULTI_STATUS },
        208 => quote! { reqwest::StatusCode::ALREADY_REPORTED },
        226 => quote! { reqwest::StatusCode::IM_USED },
        400 => quote! { reqwest::StatusCode::BAD_REQUEST },
        401 => quote! { reqwest::StatusCode::UNAUTHORIZED },
        402 => quote! { reqwest::StatusCode::PAYMENT_REQUIRED },
        403 => quote! { reqwest::StatusCode::FORBIDDEN },
        404 => quote! { reqwest::StatusCode::NOT_FOUND },
        405 => quote! { reqwest::StatusCode::METHOD_NOT_ALLOWED },
        406 => quote! { reqwest::StatusCode::NOT_ACCEPTABLE },
        407 => quote! { reqwest::StatusCode::PROXY_AUTHENTICATION_REQUIRED },
        408 => quote! { reqwest::StatusCode::REQUEST_TIMEOUT },
        409 => quote! { reqwest::StatusCode::CONFLICT },
        410 => quote! { reqwest::StatusCode::GONE },
        411 => quote! { reqwest::StatusCode::LENGTH_REQUIRED },
        412 => quote! { reqwest::StatusCode::PRECONDITION_FAILED },
        413 => quote! { reqwest::StatusCode::PAYLOAD_TOO_LARGE },
        414 => quote! { reqwest::StatusCode::URI_TOO_LONG },
        415 => quote! { reqwest::StatusCode::UNSUPPORTED_MEDIA_TYPE },
        416 => quote! { reqwest::StatusCode::RANGE_NOT_SATISFIABLE },
        417 => quote! { reqwest::StatusCode::EXPECTATION_FAILED },
        418 => quote! { reqwest::StatusCode::IM_A_TEAPOT },
        421 => quote! { reqwest::StatusCode::MISDIRECTED_REQUEST },
        422 => quote! { reqwest::StatusCode::UNPROCESSABLE_ENTITY },
        423 => quote! { reqwest::StatusCode::LOCKED },
        424 => quote! { reqwest::StatusCode::FAILED_DEPENDENCY },
        426 => quote! { reqwest::StatusCode::UPGRADE_REQUIRED },
        428 => quote! { reqwest::StatusCode::PRECONDITION_REQUIRED },
        429 => quote! { reqwest::StatusCode::TOO_MANY_REQUESTS },
        431 => quote! { reqwest::StatusCode::REQUEST_HEADER_FIELDS_TOO_LARGE },
        451 => quote! { reqwest::StatusCode::UNAVAILABLE_FOR_LEGAL_REASONS },
        500 => quote! { reqwest::StatusCode::INTERNAL_SERVER_ERROR },
        501 => quote! { reqwest::StatusCode::NOT_IMPLEMENTED },
        502 => quote! { reqwest::StatusCode::BAD_GATEWAY },
        503 => quote! { reqwest::StatusCode::SERVICE_UNAVAILABLE },
        504 => quote! { reqwest::StatusCode::GATEWAY_TIMEOUT },
        505 => quote! { reqwest::StatusCode::HTTP_VERSION_NOT_SUPPORTED },
        506 => quote! { reqwest::StatusCode::VARIANT_ALSO_NEGOTIATES },
        507 => quote! { reqwest::StatusCode::INSUFFICIENT_STORAGE },
        508 => quote! { reqwest::StatusCode::LOOP_DETECTED },
        510 => quote! { reqwest::StatusCode::NOT_EXTENDED },
        511 => quote! { reqwest::StatusCode::NETWORK_AUTHENTICATION_REQUIRED },
        _ => {
            // Fall back to numeric for uncommon status codes
            quote! { #status }
        }
    }
}

fn status_code_to_variant_name(status: u16) -> String {
    match status {
        400 => "BadRequest",
        401 => "Unauthorized",
        402 => "PaymentRequired",
        403 => "Forbidden",
        404 => "NotFound",
        405 => "MethodNotAllowed",
        406 => "NotAcceptable",
        407 => "ProxyAuthenticationRequired",
        408 => "RequestTimeout",
        409 => "Conflict",
        410 => "Gone",
        411 => "LengthRequired",
        412 => "PreconditionFailed",
        413 => "PayloadTooLarge",
        414 => "UriTooLong",
        415 => "UnsupportedMediaType",
        416 => "RangeNotSatisfiable",
        417 => "ExpectationFailed",
        418 => "ImATeapot",
        421 => "MisdirectedRequest",
        422 => "UnprocessableEntity",
        423 => "Locked",
        424 => "FailedDependency",
        425 => "TooEarly",
        426 => "UpgradeRequired",
        428 => "PreconditionRequired",
        429 => "TooManyRequests",
        431 => "RequestHeaderFieldsTooLarge",
        451 => "UnavailableForLegalReasons",
        500 => "InternalServerError",
        501 => "NotImplemented",
        502 => "BadGateway",
        503 => "ServiceUnavailable",
        504 => "GatewayTimeout",
        505 => "HttpVersionNotSupported",
        506 => "VariantAlsoNegotiates",
        507 => "InsufficientStorage",
        508 => "LoopDetected",
        510 => "NotExtended",
        511 => "NetworkAuthenticationRequired",
        _ => return format!("Status{}", status),
    }
    .to_string()
}

/// Builds error handling match arms and endpoint-specific error metadata.
fn generate_error_handling(
    operation_name: &str,
    operation_origin: &str,
    error_responses: &[(u16, &openapiv3::ObjectOrReference<openapiv3::Response>)],
    spec: &OpenAPI,
    symbols: &mut crate::symbol::SymbolRegistry,
) -> Result<ErrorGeneration, String> {
    if error_responses.is_empty() {
        return Ok(ErrorGeneration {
            match_arms: Vec::new(),
            body_type: quote! { crate::error::UnknownApiBody },
            body_definition: None,
        });
    }

    use heck::ToUpperCamelCase;

    let mut entries = Vec::new();

    for (status_code, response_ref) in error_responses {
        let status_const = status_code_to_constant(*status_code);
        let body_kind = match extract_error_schema_ident(response_ref, spec) {
            Some(ident) => BodyKind::Schema(ident),
            None if response_has_content(response_ref, spec) => BodyKind::Unknown,
            None => BodyKind::Empty,
        };
        entries.push(ErrorEntry {
            status_code: *status_code,
            status_const,
            body_kind,
        });
    }

    if entries.is_empty() {
        return Ok(ErrorGeneration {
            match_arms: Vec::new(),
            body_type: quote! { crate::error::UnknownApiBody },
            body_definition: None,
        });
    }

    let enum_name = format!("{}ErrorBody", operation_name.to_upper_camel_case());
    symbols.reserve(
        enum_name.clone(),
        format!("error response body for {operation_origin}"),
    )?;
    let enum_ident = Ident::new(&enum_name, Span::call_site());

    let mut variant_defs = Vec::new();
    let mut problem_arms = Vec::new();
    let mut seen_variants: Vec<String> = Vec::new();
    let mut match_arms = Vec::new();

    for entry in entries {
        let status_const = entry.status_const;
        let variant_name = status_code_to_variant_name(entry.status_code);
        let variant_ident = Ident::new(&variant_name, Span::call_site());
        let body_kind = entry.body_kind;

        if !seen_variants.contains(&variant_name) {
            match &body_kind {
                BodyKind::Schema(ident) => {
                    variant_defs.push(quote! { #variant_ident(#ident), });
                    if ident == "Problem" {
                        problem_arms
                            .push(quote! { Self::#variant_ident(problem) => Some(problem), });
                    }
                }
                BodyKind::Unknown => {
                    variant_defs.push(quote! { #variant_ident(crate::error::UnknownApiBody), });
                    problem_arms.push(quote! {
                        Self::#variant_ident(body) => crate::error::ProblemDetails::problem(body),
                    });
                }
                BodyKind::Empty => {
                    variant_defs.push(quote! { #variant_ident, });
                }
            }
            seen_variants.push(variant_name.clone());
        }

        match body_kind {
            BodyKind::Schema(ident) => {
                match_arms.push(quote! {
                    #status_const => {
                        Err(crate::error::SdkError::from_response(response, |raw| {
                            serde_json::from_slice::<#ident>(raw).map(#enum_ident::#variant_ident)
                        }).await)
                    }
                });
            }
            BodyKind::Unknown => {
                match_arms.push(quote! {
                    #status_const => {
                        Err(crate::error::SdkError::from_response(response, |raw| {
                            Ok(#enum_ident::#variant_ident(crate::error::UnknownApiBody::from_bytes(raw)))
                        }).await)
                    }
                });
            }
            BodyKind::Empty => {
                match_arms.push(quote! {
                    #status_const => {
                        Err(crate::error::SdkError::from_response(response, |_| Ok(#enum_ident::#variant_ident)).await)
                    }
                });
            }
        }
    }

    let problem_body = if problem_arms.is_empty() {
        quote! { None }
    } else if problem_arms.len() == variant_defs.len() {
        quote! { match self { #(#problem_arms)* } }
    } else {
        quote! { match self { #(#problem_arms)* _ => None } }
    };

    let body_definition = Some(quote! {
        #[derive(Debug, PartialEq)]
        pub enum #enum_ident {
            #(#variant_defs)*
        }
        impl crate::error::ProblemDetails for #enum_ident {
            fn problem(&self) -> Option<&crate::resources::common::Problem> {
                #problem_body
            }
        }
    });

    Ok(ErrorGeneration {
        match_arms,
        body_type: quote! { #enum_ident },
        body_definition,
    })
}

fn extract_error_schema_ident(
    response_ref: &openapiv3::ObjectOrReference<openapiv3::Response>,
    spec: &OpenAPI,
) -> Option<Ident> {
    match response_ref {
        openapiv3::ObjectOrReference::Ref {
            ref_path: reference,
            ..
        } => {
            if let Some(schema_name) = reference.strip_prefix("#/components/schemas/") {
                Some(Ident::new(schema_name, Span::call_site()))
            } else if let Some(response_name) = reference.strip_prefix("#/components/responses/") {
                let components = spec.components.as_ref()?;
                let response_entry = components.responses.get(response_name)?;
                match response_entry {
                    openapiv3::ObjectOrReference::Object(response) => {
                        extract_schema_from_response(response)
                    }
                    openapiv3::ObjectOrReference::Ref {
                        ref_path: reference,
                        ..
                    } => {
                        let nested_ref = openapiv3::ObjectOrReference::Ref {
                            ref_path: reference.clone(),
                            summary: None,
                            description: None,
                        };
                        extract_error_schema_ident(&nested_ref, spec)
                    }
                }
            } else {
                None
            }
        }
        openapiv3::ObjectOrReference::Object(response) => extract_schema_from_response(response),
    }
}

fn extract_schema_from_response(response: &openapiv3::Response) -> Option<Ident> {
    let media_type = crate::preferred_response_media_type(&response.content)?;
    let schema_ref = crate::oas::schema_object(media_type.schema.as_ref()?)?;
    match schema_ref {
        openapiv3::ObjectOrReference::Ref {
            ref_path: reference,
            ..
        } => {
            let schema_name = reference.strip_prefix("#/components/schemas/")?;
            Some(Ident::new(schema_name, Span::call_site()))
        }
        openapiv3::ObjectOrReference::Object(_) => None,
    }
}

fn response_has_content(
    response_ref: &openapiv3::ObjectOrReference<openapiv3::Response>,
    spec: &OpenAPI,
) -> bool {
    match response_ref {
        openapiv3::ObjectOrReference::Object(response) => !response.content.is_empty(),
        openapiv3::ObjectOrReference::Ref {
            ref_path: reference,
            ..
        } => {
            let Some(response_name) = reference.strip_prefix("#/components/responses/") else {
                return false;
            };
            let Some(components) = &spec.components else {
                return false;
            };
            let Some(response_ref) = components.responses.get(response_name) else {
                return false;
            };
            response_has_content(response_ref, spec)
        }
    }
}

/// Handles operations lacking explicit success responses by only validating the status.
fn generate_no_success_response_handling(
    error_generation: &ErrorGeneration,
) -> Result<TokenStream, String> {
    let error_arms = &error_generation.match_arms;

    Ok(quote! {
        let status = response.status();
        if status.is_success() {
            Ok(())
        } else {
            match status {
                #(#error_arms)*
                _ => {
                    Err(crate::error::SdkError::unexpected_response(response).await)
                }
            }
        }
    })
}

/// Produces response handling logic for operations with one successful status code.
fn generate_single_response_handling(
    operation_name: &str,
    (status, response_ref): &(u16, &openapiv3::ObjectOrReference<openapiv3::Response>),
    error_generation: &ErrorGeneration,
) -> Result<TokenStream, String> {
    let status_code = *status;
    let status_const = status_code_to_constant(status_code);

    let has_content = match response_ref {
        openapiv3::ObjectOrReference::Ref { .. } => true,
        openapiv3::ObjectOrReference::Object(response) => response
            .content
            .get("application/problem+json")
            .or_else(|| response.content.get("application/json"))
            .and_then(|mt| mt.schema.as_ref())
            .is_some(),
    };

    let error_arms = &error_generation.match_arms;

    if has_content {
        let response_type = get_response_type_for_single(operation_name, response_ref)?;
        Ok(quote! {
            let status = response.status();
            match status {
                #status_const => {
                    let data: #response_type = response.json().await?;
                    Ok(data)
                }
                #(#error_arms)*
                _ => {
                    Err(crate::error::SdkError::unexpected_response(response).await)
                }
            }
        })
    } else {
        Ok(quote! {
            let status = response.status();
            match status {
                #status_const => Ok(()),
                #(#error_arms)*
                _ => {
                    Err(crate::error::SdkError::unexpected_response(response).await)
                }
            }
        })
    }
}

/// Emits response handling that deserializes into an enum for multi-status operations.
fn generate_multi_response_handling(
    operation_name: &str,
    success_responses: &[(u16, &openapiv3::ObjectOrReference<openapiv3::Response>)],
    error_generation: &ErrorGeneration,
) -> Result<TokenStream, String> {
    use heck::ToUpperCamelCase;

    let response_type_name = format!("{}Response", operation_name.to_upper_camel_case());
    let response_type = Ident::new(&response_type_name, Span::call_site());

    let mut match_arms = Vec::new();
    for (status_code, response_ref) in success_responses {
        let status_const = status_code_to_constant(*status_code);
        let variant_name = format!("Status{}", status_code);
        let variant = Ident::new(&variant_name, Span::call_site());

        // Determine the actual type for this response
        let (has_content, inner_type) = match response_ref {
            openapiv3::ObjectOrReference::Ref {
                ref_path: reference,
                ..
            } => {
                // Referenced response - extract schema name
                let schema_name = reference
                    .strip_prefix("#/components/responses/")
                    .or_else(|| reference.strip_prefix("#/components/schemas/"))
                    .ok_or_else(|| format!("Invalid response reference: {}", reference))?;
                let type_ident = Ident::new(schema_name, Span::call_site());
                (true, quote! { #type_ident })
            }
            openapiv3::ObjectOrReference::Object(resp) => {
                // Check if response has content with a schema
                if let Some(media_type) = crate::preferred_response_media_type(&resp.content) {
                    if let Some(schema_ref) = media_type
                        .schema
                        .as_ref()
                        .and_then(crate::oas::schema_object)
                    {
                        match schema_ref {
                            openapiv3::ObjectOrReference::Ref {
                                ref_path: reference,
                                ..
                            } => {
                                // Schema reference - use that
                                let schema_name =
                                    reference.strip_prefix("#/components/schemas/").ok_or_else(
                                        || format!("Invalid schema reference: {}", reference),
                                    )?;
                                let type_ident = Ident::new(schema_name, Span::call_site());
                                (true, quote! { #type_ident })
                            }
                            openapiv3::ObjectOrReference::Object(_) => {
                                // Inline schema - use generated Response{status} type
                                let inner_type_name = format!(
                                    "{}Response{}",
                                    operation_name.to_upper_camel_case(),
                                    status_code
                                );
                                let type_ident = Ident::new(&inner_type_name, Span::call_site());
                                (true, quote! { #type_ident })
                            }
                        }
                    } else {
                        (false, quote! {})
                    }
                } else {
                    (false, quote! {})
                }
            }
        };

        if has_content {
            match_arms.push(quote! {
                #status_const => {
                    let data: #inner_type = response.json().await?;
                    Ok(#response_type::#variant(data))
                }
            });
        } else {
            match_arms.push(quote! {
                #status_const => Ok(#response_type::#variant)
            });
        }
    }

    let error_arms = &error_generation.match_arms;

    Ok(quote! {
        let status = response.status();
        match status {
            #(#match_arms)*
            #(#error_arms)*
            _ => {
                Err(crate::error::SdkError::unexpected_response(response).await)
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn operation_docs_include_migration_details_before_responses() {
        let operation = serde_json::from_value(json!({
            "summary": "Get a widget",
            "deprecated": true,
            "x-deprecation": {
                "description": "Use the new API.",
                "date": "2027-01-01",
                "sunset": "2027-07-01",
                "successor-version": "/v2/widgets",
                "documentation": "https://example.com/guide"
            },
            "responses": { "200": { "description": "OK" } }
        }))
        .unwrap();
        let docs = build_operation_doc_comment(&operation).unwrap().to_string();
        assert!(docs.contains("Get a widget"));
        assert!(docs.contains("**Deprecated.** Use the new API. Deprecation on 2027-01-01. Sunset on 2027-07-01. Use `/v2/widgets` instead. [Documentation](https://example.com/guide)"));
    }

    #[test]
    fn deprecated_operations_ignore_legacy_notices() {
        let operation = serde_json::from_value(json!({
            "deprecated": true,
            "x-deprecation-notice": "Old notice"
        }))
        .unwrap();
        assert_eq!(
            deprecation_doc(&operation).as_deref(),
            Some("**Deprecated.**")
        );
    }

    #[test]
    fn a_policy_link_alone_does_not_mark_an_operation_deprecated() {
        let operation = serde_json::from_value(json!({
            "x-deprecation": { "documentation": "/policy" }
        }))
        .unwrap();
        assert_eq!(
            deprecation_doc(&operation).as_deref(),
            Some("[Documentation](/policy)")
        );
    }
}
