//IntoResponse: anything with this can be sent back as a HTTP response.
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};


//Every kind of error a handler can return.
//Only database errors for now, others can be added here.
#[derive(Debug)]
pub enum AppError {
    //Holds the original sqlx error so it can be logged.
    Database(sqlx::Error),
}

//Turns a sqlx error into an AppError.
//This is what lets handlers use ? on database calls.
impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        AppError::Database(e)
    }
}

//Tells axum what to send back when a handler returns an AppError.
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::Database(e) => {
                //The real error only goes to the server logs.
                //The user just gets a basic 500, so no database details are leaked.
                tracing::error!("database error: {e}");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error").into_response()
            }
        }
    }
}
