//! The demo data of the original `db/init.sql`, adapted: users live in `users` with cancerbero roles, stock
//! reflects the demo sales (the original's trigger took each sold unit off as the rows went in), and sale totals add up.
//! It runs only when `DEMO_PASSWORD` is set, and only once.

use laravel::db::{self, Value};
use laravel::numeric::Decimal;

use crate::config::services::Demo;

/// (name, email, roles). The first five are the original's named users; the rest are clients. Managers and
/// cashiers also take reservations in the demo, so they hold the employee role too.
const STAFF: &[(&str, &str, &[&str])] = &[
    ("Admin User", "admin@example.com", &["admin"]),
    ("Manager User", "manager@example.com", &["manager", "employee"]),
    ("Employee User", "employee@example.com", &["employee"]),
    ("Cashier User", "cashier@example.com", &["cashier", "employee"]),
];
const CLIENTS: &[(&str, &str)] = &[
    ("Client User", "client@example.com"),
    ("Bob Smith", "bob@example.com"),
    ("Charlie Brown", "charlie@example.com"),
    ("David Jones", "david@example.com"),
    ("Eve Wilson", "eve@example.com"),
    ("Frank Miller", "frank@example.com"),
    ("Grace Lee", "grace@example.com"),
    ("Heidi Chen", "heidi@example.com"),
    ("Ivan Garcia", "ivan@example.com"),
    ("Judy Davis", "judy@example.com"),
    ("Kevin White", "kevin@example.com"),
    ("Laura Moore", "laura@example.com"),
    ("Mark Taylor", "mark@example.com"),
    ("Nancy Hill", "nancy@example.com"),
    ("Oscar Scott", "oscar@example.com"),
    ("Paul Green", "paul@example.com"),
    ("Quinn Adams", "quinn@example.com"),
    ("Rose Baker", "rose@example.com"),
    ("Steve Cook", "steve@example.com"),
    ("Tina Bell", "tina@example.com"),
    ("Avery Client", "avery@example.com"),
];

const CATEGORIES: &[&str] = &[
    "Hair Products",
    "Skincare",
    "Tools",
    "Fragrances",
    "Accessories",
    "Shampoos",
    "Conditioners",
    "Oils",
    "Pomades",
    "Gels",
    "Clippers",
    "Trimmers",
    "Scissors",
    "Combs",
    "Brushes",
    "Face Creams",
    "Aftershaves",
    "Colognes",
    "Perfumes",
    "Body Washes",
    "Apparel",
    "Gift Cards",
    "Memberships",
    "Books",
    "Education",
];

const SUPPLIERS: &[(&str, &str)] = &[
    ("Beauty Supply Co.", "contact@beautysupply.com"),
    ("Premium Tools Inc.", "info@premiumtools.com"),
    ("Organic Glow", "sales@organicglow.com"),
    ("Barber King", "orders@barberking.com"),
    ("Style Depot", "hello@styledepot.com"),
    ("Pro Hair Group", "support@prohair.com"),
    ("Main Street Beauty", "info@mainbeauty.com"),
    ("Elite Barber Gear", "sales@elitebarber.com"),
    ("Global Scissors", "contact@globalscissors.com"),
    ("Classic Cuts Supplies", "support@classiccuts.com"),
    ("Modern Salon Supply", "orders@modernsalon.com"),
    ("Fresh Look Dist.", "info@freshlook.com"),
    ("Golden Touch", "sales@goldentouch.com"),
    ("Silver Blade", "contact@silverblade.com"),
    ("Platinum Grooming", "hello@platinumgroom.com"),
    ("Iron & Silk", "info@ironsilk.com"),
    ("Velvet Finish", "sales@velvetfinish.com"),
    ("Sharp & Smooth", "contact@sharpsmooth.com"),
    ("The Grooming Box", "orders@groomingbox.com"),
    ("Luxury Barber", "support@luxbarber.com"),
    ("Standard Beauty", "info@standardbeauty.com"),
    ("Quality Groom", "sales@qualitygroom.com"),
    ("Direct Barber", "contact@directbarber.com"),
    ("Wholesale Salon", "orders@wholesalesalon.com"),
    ("Next Gen Hair", "info@nextgenhair.com"),
];

/// (name, price, duration in minutes). The duration is new: the original had none.
const SERVICES: &[(&str, &str, u32)] = &[
    ("Basic Haircut", "15.00", 30),
    ("Premium Haircut", "25.00", 45),
    ("Beard Trim", "10.00", 20),
    ("Hair Coloring", "40.00", 90),
    ("Shave & Facial", "30.00", 45),
    ("Full Grooming", "50.00", 75),
    ("Buzz Cut", "12.00", 20),
    ("Kids Cut", "12.00", 30),
    ("Senior Cut", "13.00", 30),
    ("Neck Clean Up", "5.00", 10),
    ("Hot Towel Shave", "20.00", 30),
    ("Deep Conditioning", "15.00", 30),
    ("Scalp Massage", "10.00", 15),
    ("Eyebrow Shaping", "8.00", 15),
    ("Ear Waxing", "7.00", 10),
    ("Nose Waxing", "7.00", 10),
    ("Gray Blending", "35.00", 60),
    ("Perm", "60.00", 120),
    ("Straightening", "55.00", 90),
    ("Head Shave", "18.00", 25),
    ("Manicure", "15.00", 45),
    ("Pedicure", "25.00", 60),
    ("Shoulder Massage", "12.00", 20),
    ("Black Mask", "10.00", 20),
    ("Bridal Prep", "100.00", 180),
];

/// (name, price, stock before the demo sales, category, supplier), the last two as 1-based positions.
const PRODUCTS: &[(&str, &str, i32, usize, usize)] = &[
    ("Shampoo Pro", "12.50", 20, 1, 1),
    ("Conditioner Plus", "14.00", 18, 1, 1),
    ("Beard Oil", "18.50", 10, 2, 2),
    ("Scissors Set", "45.00", 5, 3, 2),
    ("Styling Gel", "8.99", 30, 1, 1),
    ("Aftershave Balm", "15.00", 12, 2, 3),
    ("Hair Wax", "12.00", 25, 1, 1),
    ("Comb Set", "10.00", 15, 3, 2),
    ("Matte Paste", "16.00", 20, 9, 4),
    ("Clay Pomade", "17.00", 15, 9, 5),
    ("Clipper Blade Oil", "8.00", 40, 11, 4),
    ("Sanitizing Spray", "11.00", 50, 11, 5),
    ("Talc Powder", "6.00", 25, 2, 6),
    ("Moustache Wax", "10.00", 12, 8, 7),
    ("Sea Salt Spray", "14.00", 18, 1, 8),
    ("Detangling Spray", "11.50", 20, 1, 9),
    ("Silver Shampoo", "18.00", 10, 6, 10),
    ("Leave-in Cond", "13.50", 15, 7, 11),
    ("Texture Powder", "20.00", 8, 10, 12),
    ("Boar Brush", "22.00", 10, 15, 13),
    ("Fade Brush", "12.00", 15, 15, 14),
    ("Straight Razor", "35.00", 5, 11, 15),
    ("Blade Box 100", "10.00", 30, 11, 16),
    ("Cooling Mask", "12.00", 20, 16, 17),
    ("Lip Balm", "4.50", 100, 2, 18),
];

/// (date, time, status, client, employee, service), users as 1-based positions in the 25 demo users.
const RESERVATIONS: &[(&str, &str, &str, usize, usize, usize)] = &[
    ("2026-05-01", "09:00", "completed", 6, 2, 1),
    ("2026-05-01", "10:00", "completed", 7, 3, 2),
    ("2026-05-01", "11:00", "completed", 8, 4, 3),
    ("2026-05-02", "09:30", "pending", 9, 2, 4),
    ("2026-05-02", "10:30", "pending", 10, 3, 5),
    ("2026-05-02", "11:30", "cancelled", 11, 4, 1),
    ("2026-05-03", "09:00", "pending", 12, 2, 2),
    ("2026-05-03", "14:00", "pending", 13, 3, 3),
    ("2026-05-03", "15:00", "pending", 14, 4, 4),
    ("2026-05-04", "10:00", "pending", 15, 2, 5),
    ("2026-05-04", "11:00", "pending", 16, 3, 1),
    ("2026-05-04", "12:00", "pending", 17, 4, 2),
    ("2026-05-05", "09:00", "pending", 18, 2, 3),
    ("2026-05-05", "10:00", "pending", 19, 3, 4),
    ("2026-05-05", "11:00", "pending", 20, 4, 5),
    ("2026-05-06", "09:00", "pending", 21, 2, 1),
    ("2026-05-06", "10:00", "pending", 22, 3, 2),
    ("2026-05-06", "11:00", "pending", 23, 4, 3),
    ("2026-05-07", "09:00", "pending", 24, 2, 4),
    ("2026-05-07", "10:00", "pending", 25, 3, 5),
    ("2026-05-08", "09:00", "pending", 6, 4, 1),
    ("2026-05-08", "10:00", "pending", 7, 2, 2),
    ("2026-05-08", "11:00", "pending", 8, 3, 3),
    ("2026-05-09", "09:00", "pending", 9, 4, 4),
    ("2026-05-09", "10:00", "pending", 10, 2, 5),
];

/// (date, client, employee, reservation): the totals are computed from the lines below.
const SALES: &[(&str, usize, usize, Option<usize>)] = &[
    ("2026-04-20", 6, 2, Some(1)),
    ("2026-04-20", 7, 3, Some(2)),
    ("2026-04-20", 8, 4, Some(3)),
    ("2026-04-21", 9, 2, None),
    ("2026-04-21", 10, 3, None),
    ("2026-04-21", 11, 4, None),
    ("2026-04-22", 12, 2, None),
    ("2026-04-22", 13, 3, None),
    ("2026-04-22", 14, 4, None),
    ("2026-04-23", 15, 2, None),
    ("2026-04-23", 16, 3, None),
    ("2026-04-23", 17, 4, None),
    ("2026-04-24", 18, 2, None),
    ("2026-04-24", 19, 3, None),
    ("2026-04-24", 20, 4, None),
    ("2026-04-25", 21, 2, None),
    ("2026-04-25", 22, 3, None),
    ("2026-04-25", 23, 4, None),
    ("2026-04-26", 24, 2, None),
    ("2026-04-26", 25, 3, None),
    ("2026-04-26", 6, 4, None),
    ("2026-04-27", 7, 2, None),
    ("2026-04-27", 8, 3, None),
    ("2026-04-27", 9, 4, None),
    ("2026-04-28", 10, 2, None),
];

/// (sale, product, unit price), one unit each.
const PRODUCT_LINES: &[(usize, usize, &str)] = &[
    (4, 1, "15.00"),
    (5, 4, "45.00"),
    (6, 1, "12.50"),
    (7, 3, "18.50"),
    (8, 6, "15.00"),
    (9, 2, "14.00"),
    (10, 7, "12.00"),
    (11, 5, "8.99"),
    (12, 6, "15.00"),
    (13, 8, "10.00"),
    (14, 7, "12.00"),
    (15, 3, "18.50"),
    (16, 1, "12.50"),
    (17, 2, "14.00"),
    (18, 8, "10.00"),
    (19, 6, "15.00"),
    (20, 4, "45.00"),
    (21, 1, "12.50"),
    (22, 3, "18.50"),
    (23, 6, "15.00"),
    (24, 2, "14.00"),
    (25, 7, "12.00"),
    (1, 1, "12.50"),
    (2, 2, "14.00"),
    (3, 3, "18.50"),
];

/// (sale, service, unit price): sale `n` took service `n`.
const SERVICE_LINES: &[(usize, usize, &str)] = &[
    (1, 1, "15.00"),
    (2, 2, "25.00"),
    (3, 3, "10.00"),
    (4, 4, "40.00"),
    (5, 5, "30.00"),
    (6, 6, "50.00"),
    (7, 7, "12.00"),
    (8, 8, "12.00"),
    (9, 9, "13.00"),
    (10, 10, "5.00"),
    (11, 11, "20.00"),
    (12, 12, "15.00"),
    (13, 13, "10.00"),
    (14, 14, "8.00"),
    (15, 15, "7.00"),
    (16, 16, "7.00"),
    (17, 17, "35.00"),
    (18, 18, "60.00"),
    (19, 19, "55.00"),
    (20, 20, "18.00"),
    (21, 21, "15.00"),
    (22, 22, "25.00"),
    (23, 23, "12.00"),
    (24, 24, "10.00"),
    (25, 25, "100.00"),
];

fn money(text: &str) -> Decimal {
    text.parse().expect("a valid amount")
}

/// The ids of a table's rows in insertion order.
async fn ids(table: &str) -> laravel::Result<Vec<u64>> {
    let rows = db::table(table).order_by("id").pluck::<u64>("id").await?;

    Ok(rows)
}

pub async fn seed() -> laravel::Result<()> {
    let Some(password) = laravel::config()
        .section::<Demo>()
        .password
        .clone()
        .filter(|p| !p.is_empty())
    else {
        return Ok(());
    };
    if db::table("categories").count().await? > 0 {
        return Ok(());
    }

    let hash = laravel::hash::make(&password).await?;
    let now = laravel::now();

    // Users 1-4 are staff, 5-25 clients: the order the original's reservations and sales point at.
    let people = STAFF.iter().map(|(n, e, _)| (*n, *e)).chain(CLIENTS.iter().copied());
    let mut users = Vec::new();
    for (name, email) in people {
        db::query!(
            "INSERT INTO users (name, email, password, email_verified_at, created_at, updated_at)
             VALUES ({name}, {email}, {hash}, {now}, {now}, {now})"
        )
        .insert()
        .await?;
        let id = db::query!("SELECT id FROM users WHERE email = {email}")
            .scalar::<u64>()
            .await?
            .unwrap();
        users.push(id);
    }
    let staff_roles = STAFF.iter().map(|(_, _, roles)| *roles);
    for (id, roles) in users.iter().zip(staff_roles.chain(std::iter::repeat(&["client"][..]))) {
        for &role in roles {
            db::query!(
                "INSERT INTO user_roles (user_id, role_id, created_at, updated_at)
                 SELECT {id}, id, {now}, {now} FROM roles WHERE name = {role}"
            )
            .insert()
            .await?;
        }
    }

    for &name in CATEGORIES {
        db::query!("INSERT INTO categories (name, created_at, updated_at) VALUES ({name}, {now}, {now})")
            .insert()
            .await?;
    }
    for &(name, contact) in SUPPLIERS {
        db::query!(
            "INSERT INTO suppliers (name, contact, created_at, updated_at) VALUES ({name}, {contact}, {now}, {now})"
        )
        .insert()
        .await?;
    }
    for &(name, price, minutes) in SERVICES {
        let (price, minutes) = (money(price), minutes);
        db::query!(
            "INSERT INTO services (name, price, duration_minutes, created_at, updated_at)
             VALUES ({name}, {price}, {minutes}, {now}, {now})"
        )
        .insert()
        .await?;
    }
    let (categories, suppliers, services) = (
        ids("categories").await?,
        ids("suppliers").await?,
        ids("services").await?,
    );
    for &(name, price, stock, category, supplier) in PRODUCTS {
        let (price, stock) = (money(price), stock);
        let (category, supplier) = (categories[category - 1], suppliers[supplier - 1]);
        db::query!(
            "INSERT INTO products (name, price, stock, category_id, supplier_id, created_at, updated_at)
             VALUES ({name}, {price}, {stock}, {category}, {supplier}, {now}, {now})"
        )
        .insert()
        .await?;
    }
    let products = ids("products").await?;

    for &(date, time, status, client, employee, service) in RESERVATIONS {
        let (client, employee, service) = (users[client - 1], users[employee - 1], services[service - 1]);
        db::query!(
            "INSERT INTO reservations (date, time, status, client_id, employee_id, service_id, created_at, updated_at)
             VALUES ({date}, {time}, {status}, {client}, {employee}, {service}, {now}, {now})"
        )
        .insert()
        .await?;
    }
    let reservations = ids("reservations").await?;

    for &(date, client, employee, reservation) in SALES {
        let (client, employee) = (users[client - 1], users[employee - 1]);
        let reservation: Value = reservation.map(|r| reservations[r - 1]).into();
        db::query!(
            "INSERT INTO sales (date, client_id, employee_id, reservation_id, created_at, updated_at)
             VALUES ({date}, {client}, {employee}, {reservation}, {now}, {now})"
        )
        .insert()
        .await?;
    }
    let sales = ids("sales").await?;

    for &(sale, product, price) in PRODUCT_LINES {
        let (sale, product, price) = (sales[sale - 1], products[product - 1], money(price));
        db::query!(
            "INSERT INTO sale_detail_products (sale_id, product_id, quantity, unit_price, created_at, updated_at)
             VALUES ({sale}, {product}, 1, {price}, {now}, {now})"
        )
        .insert()
        .await?;
        db::query!("UPDATE products SET stock = stock - 1 WHERE id = {product}")
            .update()
            .await?;
    }
    for &(sale, service, price) in SERVICE_LINES {
        let (sale, service, price) = (sales[sale - 1], services[service - 1], money(price));
        db::query!(
            "INSERT INTO sale_detail_services (sale_id, service_id, quantity, unit_price, created_at, updated_at)
             VALUES ({sale}, {service}, 1, {price}, {now}, {now})"
        )
        .insert()
        .await?;
    }
    db::query!(
        "UPDATE sales SET total =
            COALESCE((SELECT SUM(quantity * unit_price) FROM sale_detail_products WHERE sale_id = sales.id), 0) +
            COALESCE((SELECT SUM(quantity * unit_price) FROM sale_detail_services WHERE sale_id = sales.id), 0)"
    )
    .update()
    .await?;

    Ok(())
}
