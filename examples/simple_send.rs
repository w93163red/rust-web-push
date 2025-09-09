use web_push::*;
use axum::{response::IntoResponse, routing::get, Router};
use axum_streams::StreamBodyAs;
use tokio::{net::TcpListener, task};

async fn infinite_stream() -> impl IntoResponse {
    StreamBodyAs::text(futures_lite::stream::repeat(
        "lorem ipsum dolor sit amet consecutor".into(),
    ))
}

async fn evil_server(listener: TcpListener) {
    let app = Router::new()
        .route("/", get(infinite_stream))
        .route("/", axum::routing::post(infinite_stream));
    axum::serve(listener, app).await.unwrap();
}

const MAX_CONTENT_LENGTH: usize = 512_000;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync + 'static>> {
    task::spawn(evil_server(
        TcpListener::bind("127.0.0.1:8000")
            .await
            .unwrap(),
    ));

    let mut push_payload: Option<String> = None;
    let mut encoding: Option<String> = None;
    let mut ttl: Option<u32> = None;

    let ece_scheme = match encoding.as_deref() {
        Some("aes128gcm") => ContentEncoding::Aes128Gcm,
        Some("aesgcm") => ContentEncoding::AesGcm,
        None => ContentEncoding::Aes128Gcm,
        Some(_) => panic!("Content encoding can only be 'aes128gcm' or 'aesgcm'"),
    };

    let subscription_info: SubscriptionInfo = SubscriptionInfo::new(
        "http://127.0.0.1:8000",
      "BLMbF9ffKBiWQLCKvTHb6LO8Nb6dcUh6TItC455vu2kElga6PQvUmaFyCdykxY2nOSSL3yKgfbmFLRTUaGv4yV8",
        "xS03Fi5ErfTNH_l9WHE9Ig"
    );

    let mut builder = WebPushMessageBuilder::new(&subscription_info);

    if let Some(ref payload) = push_payload {
        builder.set_payload(ece_scheme, payload.as_bytes());
    } else {
        builder.set_payload(ece_scheme, "Hello world!".as_bytes());
    }

    if let Some(time) = ttl {
        builder.set_ttl(time);
    }

    let client = IsahcWebPushClient::new()?;

    let result = client.send(builder.build()?).await;

    if let Err(error) = result {
        println!("An error occured: {:?}", error);
    }

    Ok(())
}
