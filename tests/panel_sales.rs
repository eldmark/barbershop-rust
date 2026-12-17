//! Sales through HTTP: list, new sale, invoice view and voiding, per role.

mod common;

use app::models::{Product, Sale};
use app::services::sales::{self, Line, NewSale};
use laravel::testing::prelude::*;
use laravel::time::civil;
use serde_json::{Value, json};

struct Shop {
    client: app::models::User,
    barber: app::models::User,
    gel: Product,
    cut: app::models::Service,
}

async fn shop() -> Shop {
    Shop {
        client: common::user_with_role("cliente@x.com", "client").await,
        barber: common::employee("barbero@x.com").await,
        gel: common::product("Gel fijador", "10.00", 5).await,
        cut: common::service("Corte clásico", "25.00", 30).await,
    }
}

impl Shop {
    fn body(&self, gel_units: i64) -> Value {
        json!({
            "client_id": self.client.id, "employee_id": self.barber.id,
            "products": [{"id": self.gel.id, "quantity": gel_units}],
            "services": [{"id": self.cut.id, "quantity": 1}],
        })
    }

    async fn sold(&self, units: i32) -> Sale {
        sales::create(NewSale {
            date: civil::date(2026, 6, 1),
            client_id: Some(self.client.id),
            employee_id: self.barber.id,
            reservation_id: None,
            products: vec![Line {
                id: self.gel.id,
                quantity: units,
            }],
            services: vec![Line {
                id: self.cut.id,
                quantity: 1,
            }],
        })
        .await
        .unwrap()
    }
}

#[laravel::test]
async fn the_list_and_its_data_open_for_everyone_who_reads_sales(app: Application) {
    for (role, user) in common::staff().await {
        let page = app.get("/operation/sales").acting_as(&user).await;
        let data = app
            .post("/operation/sales/data")
            .json(json!({"draw": 1, "start": 0, "length": 10}))
            .acting_as(&user)
            .await;
        if role == "client" {
            page.assert_status(401);
            data.assert_status(401);
        } else {
            page.assert_ok().assert_see("crud-index");
            data.assert_ok();
        }
    }
}

#[laravel::test]
async fn the_list_buttons_follow_the_role(app: Application) {
    let expected = [
        ("admin", true, true),
        ("manager", false, true),
        ("employee", true, false),
        ("cashier", true, false),
    ];
    for (role, user) in common::staff().await.into_iter().filter(|(role, _)| *role != "client") {
        let schema: Value = app
            .get("/operation/sales")
            .header("accept", "application/vnd.csgt.crud-index+json")
            .acting_as(&user)
            .await
            .json();
        let (_, create, destroy) = expected.iter().find(|row| row.0 == role).unwrap();
        assert_eq!(!schema["createUrl"].is_null(), *create, "{role} create");
        assert_eq!(!schema["deleteUrl"].is_null(), *destroy, "{role} void");
    }
}

#[laravel::test]
async fn the_new_sale_form_is_for_roles_that_create_sales(app: Application) {
    let shop = shop().await;
    for (role, user) in common::staff().await {
        let response = app.get("/operation/sales/create").acting_as(&user).await;
        if ["admin", "employee", "cashier"].contains(&role) {
            response
                .assert_ok()
                .assert_see("sale-form")
                .assert_see("Gel fijador")
                .assert_see("Corte clásico")
                .assert_see(&shop.client.email);
        } else {
            response.assert_status(401);
        }
    }
}

#[laravel::test]
async fn a_sale_is_recorded_by_admin_employee_and_cashier_only(app: Application) {
    let shop = shop().await;
    let mut gel_left = 5;
    for (role, user) in common::staff().await {
        let response = app.post("/operation/sales").json(shop.body(1)).acting_as(&user).await;
        if ["admin", "employee", "cashier"].contains(&role) {
            gel_left -= 1;
            let body: Value = response.assert_ok().json();
            assert_eq!(body["total"], json!("35.00"));
            assert_eq!(common::stock_of(&shop.gel).await, gel_left);
        } else {
            response.assert_status(401);
        }
    }
}

#[laravel::test]
async fn sale_errors_come_back_inline_and_write_nothing(app: Application) {
    let shop = shop().await;
    let employee = common::user_with_role("e@x.com", "employee").await;
    let before = laravel::db::table("sales").count().await.unwrap();

    let short: Value = app
        .post("/operation/sales")
        .json(shop.body(6))
        .acting_as(&employee)
        .await
        .assert_status(409)
        .json();
    assert!(short["message"].as_str().unwrap().contains("Gel fijador"), "{short}");
    app.post("/operation/sales")
        .json(json!({"client_id": shop.client.id, "employee_id": shop.barber.id, "products": [{"id": 999_999, "quantity": 1}]}))
        .acting_as(&employee)
        .await
        .assert_status(404);
    app.post("/operation/sales")
        .json(json!({"client_id": shop.client.id, "employee_id": shop.barber.id}))
        .acting_as(&employee)
        .await
        .assert_status(422);
    app.post("/operation/sales")
        .json(shop.body(0))
        .acting_as(&employee)
        .await
        .assert_status(422);

    assert_eq!(laravel::db::table("sales").count().await.unwrap(), before);
    assert_eq!(common::stock_of(&shop.gel).await, 5);
}

#[laravel::test]
async fn the_invoice_view_lists_the_lines_and_offers_voiding_to_admin_and_manager(app: Application) {
    let shop = shop().await;
    let sale = shop.sold(2).await;
    for (role, user) in common::staff().await {
        let response = app.get(format!("/operation/sales/{}", sale.id)).acting_as(&user).await;
        if role == "client" {
            response.assert_status(401);
            continue;
        }
        let page = response.assert_ok().assert_see("sale-invoice").text();
        assert!(page.contains("Gel fijador") && page.contains("Corte clásico"));
        let voidable = ["admin", "manager"].contains(&role);
        assert_eq!(
            page.contains("&quot;can_void&quot;:true") || page.contains("\"can_void\":true"),
            voidable,
            "{role}"
        );
    }
    let admin = common::user_with_role("a@x.com", "admin").await;
    app.get("/operation/sales/999999")
        .acting_as(&admin)
        .await
        .assert_status(404);
}

#[laravel::test]
async fn only_admin_and_manager_void_a_sale_and_the_stock_comes_back(app: Application) {
    let shop = shop().await;
    for (role, user) in common::staff().await {
        let sale = shop.sold(2).await;
        assert_eq!(common::stock_of(&shop.gel).await, 3);
        let response = app
            .delete(format!("/operation/sales/{}", sale.id))
            .json(json!({}))
            .acting_as(&user)
            .await;
        if ["admin", "manager"].contains(&role) {
            response.assert_ok();
            assert_eq!(common::stock_of(&shop.gel).await, 5, "{role} voided it");
            let row = Sale::query()
                .filter(Sale::id.eq(sale.id))
                .first()
                .await
                .unwrap()
                .unwrap();
            assert!(row.deleted_at.is_some());
            app.delete(format!("/operation/sales/{}", sale.id))
                .json(json!({}))
                .acting_as(&user)
                .await
                .assert_status(404);
        } else {
            response.assert_status(401);
            assert_eq!(common::stock_of(&shop.gel).await, 3, "{role} could not");
            sales::void(sale.id).await.unwrap();
        }
    }
}

#[laravel::test]
async fn a_voided_sale_leaves_the_list_but_its_invoice_stays_viewable(app: Application) {
    let shop = shop().await;
    let admin = common::user_with_role("a@x.com", "admin").await;
    let sale = shop.sold(1).await;
    app.delete(format!("/operation/sales/{}", sale.id))
        .json(json!({}))
        .acting_as(&admin)
        .await
        .assert_ok();

    let listing: Value = app
        .post("/operation/sales/data")
        .json(json!({"draw": 1, "start": 0, "length": 500}))
        .acting_as(&admin)
        .await
        .json();
    let ids: Vec<u64> = listing["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["DT_RowId"].as_u64().unwrap())
        .collect();
    assert!(!ids.contains(&sale.id));
    let page = app
        .get(format!("/operation/sales/{}", sale.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .text();
    assert!(page.contains("voided\":true") || page.contains("voided&quot;:true"));
}

#[laravel::test]
async fn a_walk_in_sale_without_client_is_listed_and_invoiced_as_final_consumer(app: Application) {
    let shop = shop().await;
    let admin = common::user_with_role("jefe@x.com", "admin").await;

    let created: Value = app
        .post("/operation/sales")
        .json(json!({"employee_id": shop.barber.id, "services": [{"id": shop.cut.id, "quantity": 1}]}))
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    let id = created["id"].as_u64().unwrap();

    app.get(format!("/operation/sales/{id}"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Consumidor final");
    app.post("/operation/sales/data")
        .json(json!({"draw": 1, "start": 0, "length": 100}))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Consumidor final");
}
