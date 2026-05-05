use actix_web::{rt, web, Error, HttpRequest, HttpResponse};
use actix_ws::Message;
use futures::StreamExt;
use tracing::{error, info, instrument, warn};

/// Echo WebSocket handler — replace the match arms with real logic.
///
/// Mount this in server/main.rs:
///   .route("/ws", web::get().to(ws::handler::ws_handler))
#[instrument(skip_all, fields(peer = ?req.peer_addr()))]
pub async fn ws_handler(
    req: HttpRequest,
    stream: web::Payload,
) -> Result<HttpResponse, Error> {
    let (res, mut session, mut stream) = actix_ws::handle(&req, stream)?;

    info!("WebSocket connection opened");

    rt::spawn(async move {
        while let Some(Ok(msg)) = stream.next().await {
            match msg {
                Message::Text(text) => {
                    info!(text = %text, "ws: text");
                    // Echo back
                    if let Err(e) = session.text(text).await {
                        error!(err = %e, "ws: send failed");
                        break;
                    }
                }
                Message::Binary(bin) => {
                    info!(bytes = bin.len(), "ws: binary");
                    if let Err(e) = session.binary(bin).await {
                        error!(err = %e, "ws: send failed");
                        break;
                    }
                }
                Message::Ping(ping) => {
                    if let Err(e) = session.pong(&ping).await {
                        error!(err = %e, "ws: pong failed");
                        break;
                    }
                }
                Message::Close(reason) => {
                    info!(?reason, "ws: client closed");
                    let _ = session.close(reason).await;
                    break;
                }
                Message::Continuation(_) => {
                    warn!("ws: continuation frames not handled");
                }
                Message::Nop | Message::Pong(_) => {}
            }
        }

        info!("WebSocket connection closed");
    });

    Ok(res)
}
