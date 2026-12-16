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
    /// Allow set HTTP status code for response.
    pub fn status(mut self, status: http::StatusCode) -> Self {
        *self.inner.status_mut() = status;
        self
    }

    /// Allow set HTTP version for response.
    ///
    /// By default, responses use HTTP/1.1.
    pub fn version(mut self, version: http::Version) -> Self {
        *self.inner.version_mut() = version;
        self
    }

    /// Allow add a header to response.
    pub fn header<K>(mut self, key: K, value: http::header::HeaderValue) -> Self
    where
        K: http::header::IntoHeaderName,
    {
        self.inner.headers_mut().append(key, value);
        self
    }

    /// Allow set headers for response.
    pub fn headers(mut self, headers: HeaderMap) -> Self {
        *self.inner.headers_mut() = headers;
        self
    }

    /// Allow set an empty body and creates the final `Response`.
    pub fn empty(mut self) -> Response {
        *self.inner.body_mut() = HttpBody::empty();
        self.build()
    }

    /// Allow set body from a text string and creates the final `Response`.
    pub fn text(mut self, text: &str) -> Response {
        *self.inner.body_mut() = HttpBody::text(text);
        self.build()
    }

    /// Allow set body with bytes and creates the final `Response`.
    pub fn bytes(mut self, bytes: &[u8]) -> Response {
        *self.inner.body_mut() = HttpBody::bytes(bytes);
        self.build()
    }

    /// Allow set body and creates the final `Response`.
    pub fn body(mut self, body: HttpBody) -> Response {
        *self.inner.body_mut() = body;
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
    pub fn builder() -> ResponseBuilder {
        ResponseBuilder {
            inner: http::Response::new(HttpBody::empty()),
        }
    }

    /// Returns a status code
    pub fn status(&self) -> StatusCode {
        self.inner.status()
    }

    /// Returns a mutable status code
    pub fn status_mut(&mut self) -> &mut StatusCode {
        self.inner.status_mut()
    }

    /// Returns headers
    pub fn headers(&self) -> &HeaderMap {
        self.inner.headers()
    }

    /// Returns mutable headers
    pub fn headers_mut(&mut self) -> &mut HeaderMap {
        self.inner.headers_mut()
    }

    /// Converts the response into the underlying `http::Response`.
    ///
    /// This is useful when you need to work with the standard library HTTP types
    /// or pass the response to other libraries that expect `http::Response`.
    pub fn into_inner(self) -> http::Response<HttpBody> {
        self.inner
    }

    /// Returns a serializable version of inner request
    pub fn as_ref<'a>(&'a self) -> ResponseRef<'a> {
        ResponseRef {
            status: self.inner.status(),
            headers: self.inner.headers(),
        }
    }
}

impl From<StatusCode> for Response {
    fn from(value: StatusCode) -> Self {
        Response::builder().status(value).empty()
    }
}

impl From<HttpBody> for Response {
    fn from(value: HttpBody) -> Self {
        Response::builder().body(value)
    }
}

impl From<(StatusCode, HttpBody)> for Response {
    fn from((status, body): (StatusCode, HttpBody)) -> Self {
        Response::builder().status(status).body(body)
    }
}

impl From<http::response::Response<HttpBody>> for Response {
    fn from(value: http::response::Response<HttpBody>) -> Self {
        let (parts, body) = value.into_parts();
        Response::builder()
            .status(parts.status)
            .headers(parts.headers)
            .version(parts.version)
            .body(body)
    }
}
