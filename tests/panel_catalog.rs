//! The CRUD screens of the panel (categories, suppliers, services, products) and the restock action, per role.

mod common;

use app::models::{Category, Product, Service, Supplier};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Who may open each screen (the matrix of docs/parity.md); everyone else gets 401.
const READERS: &[(&str, &[&str])] = &[
    ("/inventory/categories", &["admin", "manager"]),
    ("/inventory/suppliers", &["admin", "manager"]),
    ("/inventory/products", &["admin", "manager", "employee", "cashier"]),
    ("/catalogs/services", &["admin", "manager", "employee", "cashier"]),
];

#[laravel::test]
async fn each_screen_opens_only_for_the_roles_that_read_it(app: Application) {
    let staff = common::staff().await;
    for (path, readers) in READERS {
        for (role, user) in &staff {
            let role = *role;
            let response = app.get(*path).acting_as(user).await;
            if readers.contains(&role) {
                response.assert_ok().assert_see("crud-index");
            } else {
                response.assert_status(401);
            }
            let data = app
                .post(format!("{path}/data"))
                .json(json!({"draw": 1, "start": 0, "length": 10}))
                .acting_as(user)
                .await;
            assert_eq!(data.status() == 200, readers.contains(&role), "{role} on {path}/data");
        }
        app.get(*path).await.assert_redirect_to("/login");
    }
}

#[laravel::test]
async fn only_the_writers_of_a_module_may_create_edit_or_delete(app: Application) {
    let category = laravel::model::create!(Category { name: "Cera" }).await.unwrap();
    let id = category.id;
    for (role, user) in common::staff().await {
        let allowed = role == "admin";
        let status = |ok: bool, code: u16| if ok { code } else { 401 };
        app.post("/inventory/categories")
            .json(json!({"name": format!("Nueva {role}")}))
            .acting_as(&user)
            .await
            .assert_status(status(allowed, 200));
        app.put(format!("/inventory/categories/{id}"))
            .json(json!({"name": format!("Cambiada {role}")}))
            .acting_as(&user)
            .await
            .assert_status(status(allowed, 200));
    }
}

#[laravel::test]
async fn the_manager_manages_products_and_services_but_only_reads_categories(app: Application) {
    let manager = common::user_with_role("m@x.com", "manager").await;
    let category = laravel::model::create!(Category { name: "Cera" }).await.unwrap();
    let supplier = laravel::model::create!(Supplier { name: "Prov" }).await.unwrap();

    app.post("/inventory/categories")
        .json(json!({"name": "X"}))
        .acting_as(&manager)
        .await
        .assert_status(401);
    app.post("/catalogs/services")
        .json(json!({"name": "Corte", "price": "25.00", "duration_minutes": 30}))
        .acting_as(&manager)
        .await
        .assert_status(200);
    app.post("/inventory/products")
        .json(json!({"name": "Gel", "price": "9.50", "category_id": category.id, "supplier_id": supplier.id}))
        .acting_as(&manager)
        .await
        .assert_status(200);
}

#[laravel::test]
async fn deleting_is_a_soft_delete_and_the_listing_hides_the_row(app: Application) {
    let admin = common::user_with_role("a@x.com", "admin").await;
    let category = laravel::model::create!(Category { name: "Vieja" }).await.unwrap();
    let id = category.id;

    app.delete(format!("/inventory/categories/{id}"))
        .json(json!({}))
        .acting_as(&admin)
        .await
        .assert_ok();

    let row = Category::query()
        .filter(Category::id.eq(id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert!(row.deleted_at.is_some(), "the row stays, marked deleted");
    let listing = app
        .post("/inventory/categories/data")
        .json(json!({"draw": 1, "start": 0, "length": 100}))
        .acting_as(&admin)
        .await
        .text();
    assert!(!listing.contains("Vieja"));
}

#[laravel::test]
async fn deleting_a_product_that_was_sold_does_not_hit_the_foreign_keys(app: Application) {
    let admin = common::user_with_role("a@x.com", "admin").await;
    let gel = common::product("Gel", "10.00", 5).await;
    let client = common::user("c@x.com").await;
    let barber = common::employee("b@x.com").await;
    app::services::sales::create(app::services::sales::NewSale {
        date: laravel::time::civil::date(2026, 6, 1),
        client_id: Some(client.id),
        employee_id: barber.id,
        reservation_id: None,
        products: vec![app::services::sales::Line {
            id: gel.id,
            quantity: 1,
        }],
        services: vec![],
    })
    .await
    .unwrap();

    app.delete(format!("/inventory/products/{}", gel.id))
        .json(json!({}))
        .acting_as(&admin)
        .await
        .assert_ok();

    let row = Product::query()
        .filter(Product::id.eq(gel.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert!(row.deleted_at.is_some());
}

#[laravel::test]
async fn a_service_needs_a_name_a_price_and_a_duration(app: Application) {
    let admin = common::user_with_role("a@x.com", "admin").await;

    app.post("/catalogs/services")
        .json(json!({"name": "", "price": "abc"}))
        .acting_as(&admin)
        .await
        .assert_status(422);
    app.post("/catalogs/services")
        .json(json!({"name": "Barba", "price": "15.00", "duration_minutes": 20}))
        .acting_as(&admin)
        .await
        .assert_ok();

    let service = Service::query()
        .filter(Service::name.eq("Barba"))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(service.duration_minutes, 20);
}

#[laravel::test]
async fn the_product_form_offers_live_categories_and_suppliers_and_never_writes_stock(app: Application) {
    let admin = common::user_with_role("a@x.com", "admin").await;
    let category = laravel::model::create!(Category { name: "Pomadas" }).await.unwrap();
    let supplier = laravel::model::create!(Supplier { name: "Proveedor Uno" })
        .await
        .unwrap();

    let form = app
        .get("/inventory/products/create")
        .acting_as(&admin)
        .await
        .assert_ok()
        .text();
    assert!(form.contains("Pomadas") && form.contains("Proveedor Uno"));
    assert!(!form.contains("\"field\":\"stock\""), "stock is not an input");

    app.post("/inventory/products")
        .json(json!({"name": "Pomada", "price": "12.00", "stock": 500, "category_id": category.id, "supplier_id": supplier.id}))
        .acting_as(&admin)
        .await
        .assert_ok();
    let product = Product::query()
        .filter(Product::name.eq("Pomada"))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(product.stock, 0, "a new product starts empty; restock fills it");

    app.put(format!("/inventory/products/{}", product.id))
        .json(json!({"name": "Pomada fuerte", "price": "13.00", "stock": 999, "category_id": category.id, "supplier_id": supplier.id}))
        .acting_as(&admin)
        .await
        .assert_ok();
    assert_eq!(common::stock_of(&product).await, 0);
}

#[laravel::test]
async fn restocking_adds_units_for_admin_and_manager_only(app: Application) {
    let gel = common::product("Gel", "10.00", 5).await;
    let url = format!("/inventory/products/{}/restock", gel.id);
    for role in ["employee", "cashier", "client"] {
        let user = common::user_with_role(&format!("{role}@x.com"), role).await;
        app.post(&url)
            .json(json!({"quantity": 5}))
            .acting_as(&user)
            .await
            .assert_status(401);
        app.get(&url).acting_as(&user).await.assert_status(401);
    }
    assert_eq!(common::stock_of(&gel).await, 5);

    let manager = common::user_with_role("m@x.com", "manager").await;
    app.get(&url)
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_see("restock-form");
    app.post(&url)
        .json(json!({"quantity": 7}))
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_json(json!({"stock": 12}));
    assert_eq!(common::stock_of(&gel).await, 12);
}

#[laravel::test]
async fn restocking_rejects_a_bad_quantity_and_an_unknown_product(app: Application) {
    let manager = common::user_with_role("m@x.com", "manager").await;
    let gel = common::product("Gel", "10.00", 5).await;
    let url = format!("/inventory/products/{}/restock", gel.id);

    for quantity in [json!(0), json!(-3), json!("x")] {
        app.post(&url)
            .json(json!({"quantity": quantity}))
            .acting_as(&manager)
            .await
            .assert_status(422);
    }
    app.post("/inventory/products/999999/restock")
        .json(json!({"quantity": 3}))
        .acting_as(&manager)
        .await
        .assert_status(404);
    assert_eq!(common::stock_of(&gel).await, 5);
}

#[laravel::test]
async fn each_product_has_its_own_low_stock_threshold_defaulting_to_five(app: Application) {
    let admin = common::user_with_role("a@x.com", "admin").await;
    let category = laravel::model::create!(Category { name: "Pomadas" }).await.unwrap();
    let supplier = laravel::model::create!(Supplier { name: "Proveedor Uno" })
        .await
        .unwrap();
    let body = |name: &str, extra: Value| {
        let mut body = json!({"name": name, "price": "12.00", "category_id": category.id, "supplier_id": supplier.id});
        body.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        body
    };

    for (name, extra) in [("Por defecto", json!({})), ("Con mínimo", json!({"min_stock": 20}))] {
        app.post("/inventory/products")
            .json(body(name, extra))
            .acting_as(&admin)
            .await
            .assert_ok();
    }
    let min_of = async |name: &str| {
        Product::query()
            .filter(Product::name.eq(name))
            .first()
            .await
            .unwrap()
            .unwrap()
            .min_stock
    };
    assert_eq!(min_of("Por defecto").await, 5);
    assert_eq!(min_of("Con mínimo").await, 20);

    let id = Product::query()
        .filter(Product::name.eq("Con mínimo"))
        .first()
        .await
        .unwrap()
        .unwrap()
        .id;
    app.put(format!("/inventory/products/{id}"))
        .json(body("Con mínimo", json!({"min_stock": 8})))
        .acting_as(&admin)
        .await
        .assert_ok();
    assert_eq!(min_of("Con mínimo").await, 8);

    app.post("/inventory/products/data")
        .json(json!({"draw": 1, "start": 0, "length": 100}))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Bajo");
}
