use axum::{
    extract::multipart::MultipartError,
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};

use gisst::error::Table;
use minijinja::{Environment, context};
use std::error::Error;
use std::fmt::Debug;
use tracing::error;
use uuid::Uuid;

#[derive(thiserror::Error, Debug)]
pub enum TUSCreate {
    #[error("Missing upload length header")]
    MissingUploadLengthHeader,
    #[error("Missing upload metadata header")]
    MissingUploadMetadataHeader,
    #[error("Missing upload metadata header value {0}")]
    MissingUploadMetadataHeaderValue(String),
    #[error("storage error")]
    Storage(#[from] gisst::error::Storage),
    #[error("database error")]
    Sql(#[from] sqlx::Error),
}

#[allow(clippy::module_name_repetitions)]
#[derive(thiserror::Error)]
pub enum ServerError {
    #[error("database error")]
    Sql(#[from] sqlx::Error),
    #[error("database migration error")]
    SqlMigration(#[from] sqlx::migrate::MigrateError),
    #[error("search index error")]
    SearchIndex(#[from] gisst::error::SearchIndex),
    #[error("search error")]
    Search(#[from] gisst::error::Search),
    #[error("insert error")]
    Insert(#[from] gisst::error::Insert),
    #[error("storage error")]
    Storage(#[from] gisst::error::Storage),
    #[error("file not found")]
    FileNotFound,
    #[error("IO error")]
    IO(#[from] std::io::Error),
    #[error("error with record SQL manipulation")]
    RecordManipulation(#[from] gisst::error::RecordSQL),
    #[error("{} record with uuid {} is missing", .table, .uuid)]
    RecordMissing { table: Table, uuid: Uuid },
    #[error("path prefix error")]
    PathPrefix(#[from] std::path::StripPrefixError),
    #[error("tokio task error")]
    Join(#[from] tokio::task::JoinError),
    #[error("reqwest error")]
    Reqwest(#[from] reqwest::Error),
    #[error("error rendering minijinja template")]
    MiniJinja(#[from] minijinja::Error),
    #[error("user login error")]
    AuthUserSerdeLogin(#[from] serde_json::Error),
    #[error("session error")]
    AuthSession(#[from] tower_sessions::session::Error),
    #[error("auth backend error")]
    AuthBackend(#[from] AuthError),
    #[error("auth system error")]
    AuthBackendSystem(#[from] axum_login::Error<crate::auth::AuthBackend>),
    #[error("permission denied error")]
    PermissionDenied,
    #[error("incorrect mimetype for request")]
    MimeType,
    #[error("user not logged in")]
    AuthUserNotAuthenticated,
    #[error("error linking uuid: {} to {} reference", .table, .uuid)]
    RecordLinking { table: Table, uuid: Uuid },
    #[error("multipart request error")]
    Multipart(#[from] MultipartError),
    #[error("filesystem listing error")]
    FSList(#[from] fatfs_list::error::FSList),
    #[error("subobject access error")]
    Subobject(String),
    #[error("state required for clone command")]
    StateRequired,
    #[error("clone execution error")]
    V86Clone(#[from] gisst::error::V86Clone),
    #[error("TUS upload too big to store metadata in postgres int")]
    UploadTooBig(std::num::TryFromIntError),
    #[error("TUS creation error: {0}")]
    TUSCreate(#[from] TUSCreate),
    #[error("Role index exceeds 65535, we don't support that many objects")]
    RoleIndexTooBig(std::num::TryFromIntError),
    #[error("No task ready for work yet")]
    NoTaskReady,
    #[error("Could not create worker task")]
    CreateTask(#[from] crate::task::CreateTaskError),
    #[error("Could not update task output")]
    TaskOutput(#[from] crate::task::TaskOutputError),
    #[error("Could not complete worker task")]
    CompleteTask(#[from] crate::task::CompleteTaskError),
    #[allow(unused)]
    #[error("Route not yet implemented")]
    NotYetImplemented,
    #[error("this should not be reachable!")]
    Unreachable,
}

impl Debug for ServerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{self}")?;
        if let Some(source) = self.source() {
            writeln!(f, "Caused by:\n\t{source}")?;
        }
        Ok(())
    }
}

#[allow(clippy::too_many_lines)]
impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        let mut env = Environment::new();
        // This unwrap is safe because errors can't happen before the serverstate is initialized
        env.add_template("error.html", r#"
<!DOCTYPE "html"/>
<html class="h-100" lang="en">
<head>
  <title>GISST Error</title>
</head>
<body>
  <script type="module" src="{{ base_url }}/embed/embed.js"></script>
  <gisst-embed src="https://gisst.pomona.edu/data/62f78345-b4b0-458d-a6ea-5c08724a6415?state=e32b9c0f-f56e-4a84-b2e6-e4996a82e35a" controller="off" width="320px" height="280px"></gisst-embed>
  <h1>{{ status_code }}</h1>
  <p>Oops! We've encountered a {{ status_code }}, please go back to the previous page while we sort this out.</p>
  <h2> Cryptic Error Message </h2>
  <p>{{ message }}</p>
</body>
        "#).unwrap();
        error!("{self}");
        let mut err: &(dyn std::error::Error + 'static) = &self;
        while let Some(source) = err.source() {
            error!("Caused by: {source}");
            err = source;
        }
        let error_template = env.get_template("error.html").unwrap();
        let (status, message) = match self {
            ServerError::Sql(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "database error".to_string(),
            ),
            ServerError::SqlMigration(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "database migration error".to_string(),
            ),
            ServerError::IO(_) => (StatusCode::INTERNAL_SERVER_ERROR, "IO error".to_string()),
            ServerError::Storage(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "storage error".to_string(),
            ),
            ServerError::RecordManipulation(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "record manipulation error".to_string(),
            ),
            ServerError::UploadTooBig(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "file upload error".to_string(),
            ),
            ServerError::RoleIndexTooBig(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "object linking error".to_string(),
            ),
            ServerError::RecordLinking { .. } => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "record creation error".to_string(),
            ),
            ServerError::RecordMissing { .. } => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "record update error".to_string(),
            ),
            ServerError::PathPrefix(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "file creation error".to_string(),
            ),
            ServerError::Join(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "tokio task error".to_string(),
            ),
            ServerError::FileNotFound => (StatusCode::NOT_FOUND, "file not found".to_string()),
            ServerError::NoTaskReady => (
                StatusCode::NOT_FOUND,
                "no task ready for work yet".to_string(),
            ),
            ServerError::Reqwest(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "oauth reqwest error".to_string(),
            ),
            ServerError::AuthUserSerdeLogin(_) | ServerError::AuthUserNotAuthenticated => {
                (StatusCode::INTERNAL_SERVER_ERROR, "auth error".to_string())
            }
            ServerError::MiniJinja(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "minijinja error".to_string(),
            ),
            ServerError::MimeType => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "incompatible mimetype for request".to_string(),
            ),
            ServerError::Multipart(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "multipart request error".to_string(),
            ),
            ServerError::FSList(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "filesystem listing error".to_string(),
            ),
            ServerError::Subobject(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "subobject access error".to_string(),
            ),
            ServerError::PermissionDenied => (
                StatusCode::FORBIDDEN,
                "need sufficient permissions to make changes".to_string(),
            ),
            ServerError::StateRequired => (
                StatusCode::BAD_REQUEST,
                "need a state to make a clone".to_string(),
            ),
            ServerError::V86Clone(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "v86 clone failed".to_string(),
            ),
            ServerError::CreateTask(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "could not create worker task".to_string(),
            ),
            ServerError::TaskOutput(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "could not update output for worker task".to_string(),
            ),
            ServerError::CompleteTask(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "could not complete worker task".to_string(),
            ),
            ServerError::Unreachable => {
                (StatusCode::INTERNAL_SERVER_ERROR, "uh oh error".to_string())
            }
            ServerError::AuthSession(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "auth session error".to_string(),
            ),
            ServerError::AuthBackend(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "auth backend error".to_string(),
            ),
            ServerError::AuthBackendSystem(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "auth backend internal system error".to_string(),
            ),
            ServerError::SearchIndex(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "search index error".to_string(),
            ),
            ServerError::Search(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "search error".to_string(),
            ),
            ServerError::Insert(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "database or index error".to_string(),
            ),
            ServerError::NotYetImplemented => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "not yet implemented".to_string(),
            ),
            ServerError::TUSCreate(tus_err) => (StatusCode::BAD_REQUEST, tus_err.to_string()),
        };

        let base_url = crate::server::BASE_URL.get();
        let body = Html(
            error_template
                .render(context!(base_url => base_url, status_code => status.clone().to_string(), message => message))
                .unwrap(),
        );

        (
            status,
            (
                [
                    ("Access-Control-Allow-Origin", "*"),
                    ("Cross-Origin-Opener-Policy", "same-origin"),
                    ("Cross-Origin-Resource-Policy", "same-origin"),
                    ("Cross-Origin-Embedder-Policy", "require-corp"),
                ],
                body,
            ),
        )
            .into_response()
    }
}

#[derive(thiserror::Error)]
pub enum AuthError {
    #[error("database error")]
    Sql(#[from] sqlx::Error),
    #[error("creator insert error")]
    Insert(#[from] gisst::error::Insert),
    #[error("csrf error")]
    CsrfMissing,
    #[error("user not allowed to access resource")]
    UserNotPermitted,
    #[error("token request error")]
    TokenRequest(
        #[from]
        oauth2::RequestTokenError<
            oauth2::HttpClientError<reqwest::Error>,
            oauth2::StandardErrorResponse<oauth2::basic::BasicErrorResponseType>,
        >,
    ),
    #[error("reqwest error")]
    Reqwest(#[from] reqwest::Error),
    #[error("missing user auth profile information: {}", .field)]
    MissingProfileInfo { field: String },
    #[error("error with record SQL manipulation")]
    RecordManipulation(#[from] gisst::error::RecordSQL),
}
impl Debug for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{self}")?;
        if let Some(source) = self.source() {
            writeln!(f, "Caused by:\n\t{source}")?;
        }
        Ok(())
    }
}
