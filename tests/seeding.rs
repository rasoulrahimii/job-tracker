use app::models::{JobApplication, TimelineEvent};
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_demo_seeder_fills_an_empty_tracker_once(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let applications = JobApplication::query().count().await?;

    assert!(applications >= 10);
    assert!(TimelineEvent::query().count().await? >= 8);

    app.get("/").await.assert_ok();
    app.get("/insights").await.assert_ok();
    app.get("/board").await.assert_ok();

    Ok(())
}
