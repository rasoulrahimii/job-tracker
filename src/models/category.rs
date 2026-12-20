use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::JobApplication;

/// A user-defined group of applications, such as one job search or one target market.
#[model]
pub struct Category {
    pub id: i64,
    pub name: String,
    #[default]
    pub color: String,
    pub description: Option<String>,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub job_applications: HasMany<JobApplication>,
}

impl Category {
    pub const COLORS: [&'static str; 9] = [
        "indigo", "sky", "emerald", "amber", "rose", "violet", "teal", "orange", "zinc",
    ];

    pub async fn ordered() -> laravel::Result<Vec<Category>> {
        Category::query()
            .with_count(Category::job_applications)
            .order_by(Category::position)
            .order_by(Category::id)
            .get()
            .await
    }

    /// Find a category by name, or create it with the next free color.
    pub async fn named(name: &str) -> laravel::Result<Category> {
        if let Some(category) = Category::first_where(Category::name.eq(name)).await? {
            return Ok(category);
        }

        let count = Category::query().count().await?;
        let color = Self::COLORS[usize::try_from(count).unwrap_or(0) % Self::COLORS.len()];

        create!(Category {
            name,
            color,
            position: i64::try_from(count).unwrap_or(0),
        })
        .await
    }
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        create!(Category {
            name: fake.unique().company(),
        })
    }
}
