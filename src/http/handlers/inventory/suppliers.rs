use csgt_crud::{Crud, Field, Rule};

use crate::models::Supplier;

fn crud() -> Crud<Supplier> {
    Crud::new()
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
        .soft_deletes("deleted_at")
}

csgt_crud::handlers!(crud);
