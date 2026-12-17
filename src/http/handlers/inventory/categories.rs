use csgt_crud::{Crud, Field, Rule};

use crate::models::Category;

fn crud() -> Crud<Category> {
    Crud::new()
        .title("Categorías")
        .field(Field::text("id").label("Id").editable(false))
        .field(
            Field::text("name")
                .label("Nombre")
                .rules([Rule::Required, Rule::Max(100.0)]),
        )
        .soft_deletes("deleted_at")
}

csgt_crud::handlers!(crud);
