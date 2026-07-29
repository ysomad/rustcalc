mod calc;

use axum::{Router, http::StatusCode, routing::post};

use calc::{Error, Expression, Value};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/calculate", post(calculate));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("bind 0.0.0.0:3000");
    axum::serve(listener, app).await;
}

async fn calculate(body: String) -> Result<String, (StatusCode, String)> {
    let result: Value = Expression::new(&body)
        .and_then(|expr| expr.eval())
        .map_err(status_for)?;
    Ok(result.to_string())
}

fn status_for(err: Error) -> (StatusCode, String) {
    let code = match err {
        Error::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        _ => StatusCode::BAD_REQUEST,
    };
    (code, err.to_string())
}
