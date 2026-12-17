use csgt_crud::{Crud, Field, Rule};
use laravel::db::col;

use crate::http::handlers::crud::soft_crud;
use crate::models::Supplier;

async fn crud() -> laravel::Result<Crud<Supplier>> {
    Ok(Crud::new()
        .title("Proveedores")
        .field(Field::text("id").label("Id").editable(false))
        .field(
            Field::text("name")
                .label("Nombre")
                .rules([Rule::Required, Rule::Max(100.0)]),
        )
        .field(
            Field::text("contact")
                .label("Contacto")
                .rules([Rule::Nullable, Rule::Max(150.0)]),
        )
        .filter(col("deleted_at").is_null()))
}

soft_crud!(crud, "suppliers");
