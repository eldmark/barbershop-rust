use csgt_crud::{Crud, Field, Rule};

use crate::models::Service;

fn crud() -> Crud<Service> {
    Crud::new()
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
        .soft_deletes("deleted_at")
}

csgt_crud::handlers!(crud);
