use laravel::db::Condition;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::enums::Visibility;
use crate::models::Ticket;

/// A label that groups tickets. A ticket can have many labels and a label many tickets.
#[model]
pub struct Label {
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

impl Label {
    /// Labels shown to users.
    pub fn visible() -> Condition {
        Label::is_visible.eq(true)
    }

    /// Labels hidden from users.
    pub fn hidden() -> Condition {
        Label::is_visible.eq(false)
    }

    /// Labels with the given visibility.
    pub fn with_visibility(visibility: Visibility) -> Condition {
        Label::is_visible.eq(visibility.is_visible())
    }
}

/// Builds a visible label with a random name and slug.
#[factory(Label)]
pub struct LabelFactory;

impl LabelFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Label> {
        create!(Label {
            name: fake.word(),
            slug: fake.slug(),
        })
    }
}
