use futures_util::FutureExt;
use serde_json::json;
use terminus::{HealthCheckExecutor, HealthCheckStatus};

#[tokio::test]
async fn executor_aggregates_up_and_down_results() {
    let executor = HealthCheckExecutor::new();
    let result = executor
        .execute(vec![
            Box::new(|| {
                async { Ok(terminus::HealthIndicatorService::new().check("db").up(())) }.boxed()
            }),
            Box::new(|| {
                async {
                    Ok(terminus::HealthIndicatorService::new()
                        .check("redis")
                        .down("lost"))
                }
                .boxed()
            }),
        ])
        .await
        .unwrap();

    assert_eq!(result.status, HealthCheckStatus::Error);
    assert_eq!(result.info.unwrap()["db"]["status"], "up");
    assert_eq!(result.error.unwrap()["redis"]["message"], "lost");
    assert_eq!(result.details["redis"]["status"], "down");
}

#[tokio::test]
async fn executor_reports_shutdown_status() {
    let executor = HealthCheckExecutor::new();
    executor.beforeApplicationShutdown();
    let result = executor
        .execute(vec![Box::new(|| {
            async {
                Ok(json!({ "db": { "status": "up" } })
                    .as_object()
                    .unwrap()
                    .clone())
            }
            .boxed()
        })])
        .await
        .unwrap();

    assert_eq!(result.status, HealthCheckStatus::ShuttingDown);
}
