use app::models::{Category, JobApplication};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_new_category_goes_last_and_takes_the_next_color(app: Application) -> laravel::Result<()> {
    Category::factory().create().await?;

    app.post("/categories")
        .form([("name", "Abroad"), ("description", "Roles that need a visa")])
        .await
        .assert_redirect();

    let abroad = Category::first_where(Category::name.eq("Abroad"))
        .await?
        .expect("stored");

    assert_eq!((abroad.position, abroad.color.as_str()), (1, "sky"));
    assert_eq!(abroad.description.as_deref(), Some("Roles that need a visa"));

    app.post("/categories")
        .form([("name", "Remote"), ("color", "rose")])
        .await
        .assert_redirect();

    let remote = Category::first_where(Category::name.eq("Remote"))
        .await?
        .expect("stored");

    assert_eq!((remote.position, remote.color.as_str()), (2, "rose"));

    Ok(())
}

#[laravel::test]
async fn a_category_needs_a_name_of_its_own_and_a_known_color(app: Application) -> laravel::Result<()> {
    create!(Category::factory() { name: "Abroad" }).await?;

    app.post("/categories")
        .from("/settings")
        .form([("name", "Abroad"), ("color", "beige")])
        .await
        .assert_redirect_back_with_errors(&["name", "color"]);

    app.assert_database_count("categories", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_category_can_be_renamed_and_recolored(app: Application) -> laravel::Result<()> {
    let category = create!(Category::factory() { name: "Abroad" }).await?;

    app.put(format!("/categories/{}", category.id))
        .form([("name", "Abroad"), ("color", "teal")])
        .await
        .assert_redirect();

    app.put(format!("/categories/{}", category.id))
        .form([("name", "Relocation"), ("color", "teal")])
        .await
        .assert_redirect();

    let stored = Category::find_or_fail(category.id).await?;

    assert_eq!((stored.name.as_str(), stored.color.as_str()), ("Relocation", "teal"));

    Ok(())
}

#[laravel::test]
async fn deleting_a_category_keeps_its_applications(app: Application) -> laravel::Result<()> {
    let category = Category::factory().create().await?;
    let acme = create!(JobApplication::factory() { category_id: category.id }).await?;

    app.delete(format!("/categories/{}", category.id))
        .await
        .assert_redirect();

    app.assert_model_missing(&category).await;
    assert_eq!(JobApplication::find_or_fail(acme.id).await?.category_id, None);

    Ok(())
}
