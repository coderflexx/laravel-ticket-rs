use laravel::db::Condition;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::enums::Visibility;
use crate::models::Ticket;

/// A category that groups tickets. A ticket can have many categorys and a category many tickets.
#[model]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub slug: String,
    #[default]
    pub is_visible: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to_many]
    pub tickets: BelongsToMany<Ticket>,
}

impl Category {
    /// Categorys shown to users.
    pub fn visible() -> Condition {
        Category::is_visible.eq(true)
    }

    /// Categorys hidden from users.
    pub fn hidden() -> Condition {
        Category::is_visible.eq(false)
    }

    /// Categorys with the given visibility.
    pub fn with_visibility(visibility: Visibility) -> Condition {
        Category::is_visible.eq(visibility.is_visible())
    }
}

/// Builds a visible category with a random name and slug.
#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        create!(Category {
            name: fake.word(),
            slug: fake.slug(),
        })
    }
}
