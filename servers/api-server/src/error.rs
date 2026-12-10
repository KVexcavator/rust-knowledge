use axum::{
    http::StatusCode, 
    response::IntoResponse, 
    response::Response
};

#[derive(Debug)]
pub enum Error {
    // sqlx::Error конгвертируются в код сотояния HTTP и сообщение
    Sqlx(StatusCode, String),
    // Error::NotFound исползуется для отобажения 404
    NotFound,
}

// определения типажа From для метода sqlx::Error
impl From<sqlx::Error> for Error {
    fn from(err: sqlx::Error) -> Error {
        match err {
            sqlx::Error::RowNotFound => Error::NotFound,
            _ => Error::Sqlx(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
        }
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        match self {
            Error::Sqlx(code, body ) => (code, body).into_response(),
            Error::NotFound => StatusCode::NOT_FOUND.into_response(),
        }
    }
}