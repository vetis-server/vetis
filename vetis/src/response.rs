use http::{HeaderMap, StatusCode};
use hyper_body_utils::HttpBody;
use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Serializable version of Request
pub struct ResponseRef<'a> {
    /// The request's version
    #[serde(with = "http_serde_ext::status_code")]
    pub status: http::StatusCode,

    /// The request's headers
    #[serde(with = "http_serde_ext::header_map")]
    pub headers: &'a http::HeaderMap,
}

/// Builder for creating HTTP responses.
///
/// `ResponseBuilder` provides a fluent interface for constructing HTTP responses
/// with custom status codes, headers, and body content.
///
/// # Examples
///
/// ```rust,no_run
/// use http::StatusCode;
/// use vetis::Response;
///
/// // Simple response
/// let response = Response::builder()
///     .status(StatusCode::OK)
///     .text("Hello, World!");
///
/// // Response with custom headers
/// let mut headers = http::HeaderMap::new();
/// headers.insert("content-type", "application/json".parse().unwrap());
/// let response = Response::builder()
///     .status(StatusCode::CREATED)
///     .headers(headers)
///     .text(r#"{"status": "success"}"#);
/// ```
pub struct ResponseBuilder {
    inner: http::Response<HttpBody>,
}

impl ResponseBuilder {
    /// Sets the HTTP status code for the response.
    pub fn status(mut self, status: http::StatusCode) -> Self {
        *self
            .inner
            .status_mut() = status;
        self
    }

    /// Sets the HTTP version for the response.
    ///
    /// By default, responses use HTTP/1.1.
    pub fn version(mut self, version: http::Version) -> Self {
        *self
            .inner
            .version_mut() = version;
        self
    }

    /// Adds a header to the response.
    pub fn header<K>(mut self, key: K, value: http::header::HeaderValue) -> Self
    where
        K: http::header::IntoHeaderName,
    {
        self.inner
            .headers_mut()
            .append(key, value);
        self
    }

    /// Sets the headers for the response.
    pub fn headers(mut self, headers: HeaderMap) -> Self {
        *self
            .inner
            .headers_mut() = headers;
        self
    }

    /// Sets an empty body and creates the final `Response`.
    pub fn empty(mut self) -> Response {
        *self
            .inner
            .body_mut() = HttpBody::empty();
        self.build()
    }

    /// Sets the body from a text string and creates the final `Response`.
    ///
    /// # Arguments
    ///
    /// * `text` - The response body as a text slice
    pub fn text(mut self, text: &str) -> Response {
        *self
            .inner
            .body_mut() = HttpBody::text(text);
        self.build()
    }

    /// Sets the body with bytes and creates the final `Response`.
    ///
    /// # Arguments
    ///
    /// * `bytes` - The response body as a `Bytes`
    pub fn bytes(mut self, bytes: &[u8]) -> Response {
        *self
            .inner
            .body_mut() = HttpBody::bytes(bytes);
        self.build()
    }

    /// Sets the body and creates the final `Response`.
    ///
    /// # Arguments
    ///
    /// * `body` - The response body as a `VetisBody`
    pub fn body(mut self, body: HttpBody) -> Response {
        *self
            .inner
            .body_mut() = body;
        self.build()
    }

    #[inline]
    /// Build a new `Response`
    fn build(self) -> Response {
        Response { inner: self.inner }
    }
}

/// HTTP response containing status, headers, and body.
///
/// The `Response` struct represents an HTTP response that can be sent back to clients.
/// It's created using the `Response::builder()` method and contains the response body.
///
/// # Examples
///
/// ```rust,no_run
/// use http::StatusCode;
/// use vetis::Response;
///
/// // Create a simple response
/// let response = Response::builder()
///     .status(StatusCode::OK)
///     .text("Hello, World!");
///
/// // Convert to inner http::Response if needed
/// let inner_response = response.into_inner();
/// ```
pub struct Response {
    pub(crate) inner: http::Response<HttpBody>,
}

impl Response {
    /// Creates a new `ResponseBuilder` with default settings.
    ///
    /// The builder starts with:
    /// - Status: 200 OK
    /// - Version: HTTP/1.1
    /// - No headers
    ///
    /// # Returns
    ///
    /// * `ResponseBuilder` - A response builder
    pub fn builder() -> ResponseBuilder {
        ResponseBuilder { inner: http::Response::new(HttpBody::empty()) }
    }

    /// Converts the response into the underlying `http::Response`.
    ///
    /// This is useful when you need to work with the standard library HTTP types
    /// or pass the response to other libraries that expect `http::Response`.
    ///
    /// # Returns
    ///
    /// * `http::Response<HttpBody>` - Response with HttpBody
    pub fn into_inner(self) -> http::Response<HttpBody> {
        self.inner
    }

    /// Returns a serializable version of inner request
    ///
    /// # Returns
    ///
    /// * `ResponseRef<'a>` - Response reference
    pub fn as_ref<'a>(&'a self) -> ResponseRef<'a> {
        ResponseRef { status: self.inner.status(), headers: self.inner.headers() }
    }
}

impl From<StatusCode> for Response {
    fn from(value: StatusCode) -> Self {
        Response::builder()
            .status(value)
            .empty()
    }
}
