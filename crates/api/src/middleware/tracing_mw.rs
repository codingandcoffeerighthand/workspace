use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    Error,
};
use futures::future::{ok, LocalBoxFuture, Ready};
use std::task::{Context, Poll};
use tracing::{info_span, Instrument};
use uuid::Uuid;

/// Wraps every request in a tracing span with method, path and a unique request-id.
pub struct TracingMiddleware;

impl<S, B> Transform<S, ServiceRequest> for TracingMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response   = ServiceResponse<B>;
    type Error      = Error;
    type Transform  = TracingMiddlewareSvc<S>;
    type InitError  = ();
    type Future     = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ok(TracingMiddlewareSvc { service })
    }
}

pub struct TracingMiddlewareSvc<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for TracingMiddlewareSvc<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error    = Error;
    type Future   = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let method     = req.method().to_string();
        let path       = req.path().to_string();
        let request_id = Uuid::new_v4().to_string();

        let span = info_span!(
            "http.request",
            otel.kind = "server",
            http.method = %method,
            http.target = %path,
            request_id  = %request_id,
        );

        let fut = self.service.call(req);
        Box::pin(
            async move {
                let res = fut.await?;
                tracing::info!(
                    status = res.status().as_u16(),
                    "http.response"
                );
                Ok(res)
            }
            .instrument(span),
        )
    }
}
