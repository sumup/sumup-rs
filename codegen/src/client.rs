use heck::{ToSnakeCase, ToUpperCamelCase};
use oas3::Spec as OpenAPI;
use proc_macro2::{Ident, Span};
use quote::quote;
use std::collections::HashMap;
use std::path::Path;

use crate::{
    TagSchemas,
    tag::{ResourceParents, resource_parents},
};

/// Writes the top-level API client file and tag accessors to the output directory.
pub fn generate_client_file(
    out_path: &Path,
    spec: &OpenAPI,
    tag_schemas: &HashMap<String, TagSchemas>,
) -> Result<(), String> {
    generate_client_with_parents(out_path, spec, tag_schemas, &resource_parents(spec)?)
}

pub(crate) fn generate_client_with_parents(
    out_path: &Path,
    spec: &OpenAPI,
    tag_schemas: &HashMap<String, TagSchemas>,
    parents: &ResourceParents,
) -> Result<(), String> {
    let mut client_path = out_path.to_path_buf();
    client_path.push("client.rs");

    // Sort tags alphabetically for deterministic output
    let mut sorted_tags: Vec<_> = tag_schemas.keys().collect();
    sorted_tags.sort();

    // Build a map of tag names to their deprecation notices.
    let mut tag_deprecations: HashMap<String, String> = HashMap::new();
    for tag in &spec.tags {
        if let Some(serde_json::Value::String(notice)) = tag.extensions.get("deprecation-notice") {
            tag_deprecations.insert(tag.name.clone(), notice.clone());
        }
    }

    // Generate accessor methods for each tag client
    let mut tag_methods = Vec::new();
    for tag in sorted_tags {
        if parents.contains_key(tag.as_str()) {
            continue;
        }
        let snake_tag = tag.to_snake_case();
        let method_name = Ident::new(&snake_tag, Span::call_site());
        let client_module = Ident::new(&snake_tag, Span::call_site());
        let client_type = Ident::new(
            &format!("{}Client", tag.to_upper_camel_case()),
            Span::call_site(),
        );

        let deprecation_attr = if let Some(notice) = tag_deprecations.get(tag.as_str()) {
            quote! {
                #[deprecated = #notice]
            }
        } else {
            quote! {}
        };
        let doc_comment = crate::schema::generate_doc_comment(&format!(
            "Returns a client for the {} API endpoints.",
            tag
        ));

        tag_methods.push(quote! {
            #doc_comment
            #deprecation_attr
            pub fn #method_name(&self) -> crate::resources::#client_module::#client_type<'_> {
                crate::resources::#client_module::#client_type::new(self)
            }
        });
    }

    let tokens = quote! {
        use crate::auth::Authorization;

        /// The main SumUp API client.
        ///
        /// Use this client to access different API endpoints organized by tags.
        #[derive(Debug, Clone)]
        pub struct Client {
            http_client: reqwest::Client,
            base_url: String,
            authorization: Option<Authorization>,
            timeout: std::time::Duration,
            runtime_info: Vec<(&'static str, String)>,
            deprecations: Option<std::sync::Arc<crate::deprecation::Deprecations>>,
        }

        impl Client {
            /// Returns a `reqwest::ClientBuilder` configured with the SDK's default headers.
            ///
            /// Use this when you need custom reqwest settings such as proxies, custom TLS
            /// roots, connection pooling, or redirect policies, then pass the built client
            /// to [`Client::with_client`].
            pub fn http_client_builder() -> reqwest::ClientBuilder {
                let mut default_headers = reqwest::header::HeaderMap::new();
                default_headers.insert(
                    reqwest::header::ACCEPT,
                    reqwest::header::HeaderValue::from_static("application/problem+json, application/json"),
                );

                reqwest::Client::builder()
                    .default_headers(default_headers)
            }

            fn build_http_client() -> reqwest::Client {
                Self::http_client_builder()
                    .build()
                    .expect("failed to build reqwest client with default headers")
            }

            /// Creates a new SumUp API client with the default base URL.
            /// Tries to read the authorization token from the SUMUP_API_KEY environment variable.
            /// Default timeout is 10 seconds.
            pub fn new() -> Self {
                let authorization = std::env::var("SUMUP_API_KEY")
                    .ok()
                    .map(Authorization::APIKey);
                Self {
                    http_client: Self::build_http_client(),
                    base_url: "https://api.sumup.com".to_string(),
                    authorization,
                    timeout: std::time::Duration::from_secs(10),
                    runtime_info: crate::version::runtime_info(),
                    deprecations: Some(Default::default()),
                }
            }

            /// Replaces the default API deprecation warnings on standard error.
            pub fn with_deprecation_handler(mut self, handler: impl Fn(crate::DeprecationNotice) + Send + Sync + 'static) -> Self {
                self.deprecations = Some(std::sync::Arc::new(crate::deprecation::Deprecations::new(handler)));
                self
            }

            /// Disables API deprecation warnings for this client.
            pub fn without_deprecation_warnings(mut self) -> Self {
                self.deprecations = None;
                self
            }

            pub(crate) fn report_deprecation(&self, operation_id: &'static str, headers: &reqwest::header::HeaderMap) {
                if let Some(warnings) = &self.deprecations {
                    warnings.report(operation_id, headers);
                }
            }

            /// Overrides the underlying HTTP client used for requests.
            /// Returns a new client with the provided `reqwest::Client`.
            pub fn with_client(mut self, http_client: reqwest::Client) -> Self {
                self.http_client = http_client;
                self
            }

            /// Sets the base URL for API requests.
            /// Returns a new client with the updated base URL.
            pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
                self.base_url = base_url.into();
                self
            }

            /// Sets the authorization token for API requests.
            /// Returns a new client with the updated token.
            pub fn with_authorization(mut self, auth: Authorization) -> Self {
                self.authorization = Some(auth);
                self
            }

            /// Sets the request timeout for API requests.
            /// Returns a new client with the updated timeout.
            pub fn with_timeout(mut self, timeout: std::time::Duration) -> Self {
                self.timeout = timeout;
                self
            }

            /// Returns a reference to the HTTP client.
            pub(crate) fn http_client(&self) -> &reqwest::Client {
                &self.http_client
            }

            /// Returns the base URL for the API.
            pub fn base_url(&self) -> &str {
                &self.base_url
            }

            /// Returns the authorization token if set.
            pub fn authorization(&self) -> Option<&str> {
                self.authorization.as_ref().map(|auth| auth.get_header())
            }

            /// Returns the request timeout.
            pub fn timeout(&self) -> std::time::Duration {
                self.timeout
            }

            /// Returns the runtime headers sent with each request.
            pub(crate) fn runtime_headers(&self) -> &[(&'static str, String)] {
                &self.runtime_info
            }

            /// Creates a verified events handler with an unhandled-event fallback.
            pub fn events_handler<Handler, HandlerFuture>(
                &self,
                secret: impl AsRef<[u8]>,
                fallback: Handler,
            ) -> crate::events::EventsHandler
            where
                Handler: Fn(
                        crate::events::EventNotification,
                        Self,
                    ) -> HandlerFuture
                    + Send
                    + Sync
                    + 'static,
                HandlerFuture: std::future::Future + Send + 'static,
                HandlerFuture::Output: crate::events::IntoEventHandlerResult + 'static,
            {
                crate::events::EventsHandler::new(self, secret, fallback)
            }

            #(#tag_methods)*
        }

        impl Default for Client {
            fn default() -> Self {
                Self::new()
            }
        }
    };

    let contents = crate::format_generated_code(tokens);
    std::fs::write(&client_path, &contents)
        .map_err(|e| format!("Failed to write client.rs: {}", e))?;

    Ok(())
}
