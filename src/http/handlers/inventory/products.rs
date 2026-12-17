use csgt_crud::{Crud, ExtraButton, Field, Relation, Rule};

use crate::models::{Category, Product, Supplier};

/// The form offers the live categories and suppliers, read on every render. `stock` is shown in the listing but is not a form field:
/// only a sale, a void or a restock change it, so an edit can never overwrite it.
fn crud() -> Crud<Product> {
    Crud::new()
        .title("Productos")
        .relation("category", Relation::belongs_to("categories", "category_id", "id"))
        .relation("supplier", Relation::belongs_to("suppliers", "supplier_id", "id"))
        .field(Field::text("id").label("Id").editable(false))
        .field(
            Field::text("name")
                .label("Nombre")
                .rules([Rule::Required, Rule::Max(100.0)]),
        )
        .field(
            Field::text("category.name AS category_name")
                .label("Categoría")
                .editable(false),
        )
        .field(
            Field::text("supplier.name AS supplier_name")
                .label("Proveedor")
                .editable(false),
        )
        .field(Field::numeric("price").label("Precio").decimals(2).rules([
            Rule::Required,
            Rule::Numeric,
            Rule::Min(0.0),
        ]))
        .field(Field::numeric("stock").label("Existencias").editable(false))
        .field(
            Field::numeric("min_stock")
                .label("Mínimo")
                .rules([Rule::Numeric, Rule::Min(0.0)]),
        )
        .field(
            Field::text("IF(stock <= min_stock, 'Bajo', 'Bien') AS stock_status")
                .label("Estado")
                .editable(false),
        )
        .field(
            Field::combobox_with("category_id", categories)
                .label("Categoría")
                .rules([Rule::Required]),
        )
        .field(
            Field::combobox_with("supplier_id", suppliers)
                .label("Proveedor")
                .rules([Rule::Required]),
        )
        .soft_deletes("deleted_at")
        .extra_button(
            ExtraButton::new("/inventory/products/{id}/restock")
                .title("Reabastecer")
                .icon("fa fa-boxes-stacked"),
        )
}

async fn categories() -> laravel::Result<Vec<(String, String)>> {
    let rows = Category::query()
        .filter(Category::active())
        .order_by(Category::name)
        .get()
        .await?;

    Ok(rows.into_iter().map(|c| (c.id.to_string(), c.name)).collect())
}

async fn suppliers() -> laravel::Result<Vec<(String, String)>> {
    let rows = Supplier::query()
        .filter(Supplier::active())
        .order_by(Supplier::name)
        .get()
        .await?;

    Ok(rows.into_iter().map(|s| (s.id.to_string(), s.name)).collect())
}

csgt_crud::handlers!(crud);
