use csgt_crud::{Crud, Field, Rule};
use laravel::db::col;

use crate::http::handlers::crud::soft_crud;
use crate::models::Service;

async fn crud() -> laravel::Result<Crud<Service>> {
    Ok(Crud::new()
        .title("Servicios")
        .field(Field::text("id").label("Id").editable(false))
        .field(
            Field::text("name")
                .label("Nombre")
                .rules([Rule::Required, Rule::Max(100.0)]),
        )
        .field(Field::numeric("price").label("Precio").decimals(2).rules([
            Rule::Required,
            Rule::Numeric,
            Rule::Min(0.0),
        ]))
        .field(Field::numeric("duration_minutes").label("Duración (min)").rules([
            Rule::Required,
            Rule::Integer,
            Rule::Min(5.0),
            Rule::Max(480.0),
        ]))
        .filter(col("deleted_at").is_null()))
}

soft_crud!(crud, "services");
