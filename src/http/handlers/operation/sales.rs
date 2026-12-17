//! Sales: the list (a csgt-crud screen whose create, view and void buttons follow the roles), the new-sale form,
//! the invoice view and voiding.

use csgt_crud::{Crud, Direction, ExtraButton, Field, Relation, RowOptions};
use laravel::prelude::*;
use laravel::routing::Params;
use laravel::time::civil::Date;
use laravel::view::View;
use serde_json::json;

use crate::http::handlers::crud;
use crate::models::Sale;
use crate::services::panel;
use crate::services::sales::{self, Line, NewSale};

fn list_screen() -> Crud<Sale> {
    Crud::new()
        .title("Ventas")
        .module("operation.sales")
        .relation("employee", Relation::belongs_to("users", "employee_id", "id"))
        .field(Field::text("id").label("Folio"))
        .field(Field::text("date").label("Fecha"))
        .field(Field::text("COALESCE((SELECT name FROM users WHERE users.id = sales.client_id), 'Consumidor final') AS client_name").label("Cliente"))
        .field(Field::text("employee.name AS employee_name").label("Atendió"))
        .field(Field::numeric("total").label("Total").decimals(2))
        .filter(Sale::active())
        .order_by(0, Direction::Desc)
        // A sale is never edited: it is created, viewed and voided.
        .row_options(|_| RowOptions::default().update(false))
        .extra_button(
            ExtraButton::new("/operation/sales/{id}")
                .title("Ver factura")
                .icon("fa fa-receipt"),
        )
}

/// `GET /operation/sales`.
pub async fn index(request: Request) -> laravel::Result<Response> {
    list_screen().index(&request).await
}

/// `POST /operation/sales/data`.
pub async fn data(request: Request) -> laravel::Result<Response> {
    list_screen().data(&request).await
}

/// `GET /operation/sales/create`: the new-sale form, with the live catalog.
pub async fn create(request: Request) -> laravel::Result<View> {
    let user = request.user::<crate::models::User>().await?;
    let employees = panel::people_with_role("employee").await?;
    let clients = panel::people_with_role("client").await?;

    Ok(view(
        "operation.sales_create",
        data! {
            sale_form => json!({
                "products": panel::products().await?,
                "services": panel::services().await?,
                "clients": clients,
                "employees": employees,
                "me": user.map(|user| user.id),
                "today": laravel::time::today().to_string(),
            }),
        },
    ))
}

#[laravel::input]
pub struct LineInput {
    pub id: u64,
    pub quantity: i32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewSaleInput {
    pub date: Option<Date>,
    pub client_id: Option<u64>,
    pub employee_id: u64,
    #[serde(default)]
    pub products: Vec<LineInput>,
    #[serde(default)]
    pub services: Vec<LineInput>,
}

fn lines(inputs: Vec<LineInput>) -> Vec<Line> {
    inputs
        .into_iter()
        .map(|line| Line {
            id: line.id,
            quantity: line.quantity,
        })
        .collect()
}

/// `POST /operation/sales`: records the sale. Stock and catalog errors come back as 409, 404 or 422 with a message.
pub async fn store(Valid(input): Valid<NewSaleInput>) -> laravel::Result<Json<serde_json::Value>> {
    let sale = sales::create(NewSale {
        date: input.date.unwrap_or_else(laravel::time::today),
        client_id: input.client_id,
        employee_id: input.employee_id,
        reservation_id: None,
        products: lines(input.products),
        services: lines(input.services),
    })
    .await?;

    Ok(Json(json!({ "id": sale.id, "total": sale.total })))
}

/// `GET /operation/sales/{id}`: the invoice view.
pub async fn detail(Params(id): Params<u64>, request: Request) -> laravel::Result<View> {
    let sale = panel::sale(id)
        .await?
        .ok_or_else(|| laravel::abort_with(404, "There is no such sale."))?;
    let can_void = crud::can(&request, "operation.sales.destroy").await?;

    Ok(view(
        "operation.sale",
        data! { invoice => json!({ "view": sale, "can_void": can_void }) },
    ))
}

/// `DELETE /operation/sales/{id}`: voids the sale and puts its products back on the shelf.
pub async fn destroy(Params(id): Params<u64>, request: Request) -> laravel::Result<Response> {
    sales::void(id).await?;
    request.session()?.flash("message", "Venta anulada");
    request.session()?.flash("type", "warning");
    if request.wants_json() {
        return Ok(Json("ok").into_response());
    }

    Ok(Redirect::to("/operation/sales").into_response())
}
