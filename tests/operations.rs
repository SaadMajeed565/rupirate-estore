use app::jobs::ImportProducts;
use app::models::{AdminNotification, Category, Coupon, ImportRun, Order, OrderItem, Product, SearchTerm, User};
use app::operations::{self, ReportFilter};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

async fn make_user(role: &str) -> User {
    let user = User::factory().create().await.unwrap();
    User::query()
        .filter(User::id.eq(user.id))
        .update()
        .role(role.to_string())
        .await
        .unwrap();
    User::find(user.id).await.unwrap().unwrap()
}

async fn make_category(slug: &str) -> Category {
    create!(Category {
        parent_id: None::<i64>,
        name: format!("Category {slug}"),
        slug: slug.to_string(),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap()
}

async fn make_product(category_id: i64, slug: &str, price_cents: i64, stock: i64) -> Product {
    create!(Product {
        category_id,
        brand_id: None::<i64>,
        name: format!("Product {slug}"),
        slug: slug.to_string(),
        description: Some(format!("A {slug} for testing")),
        price_cents,
        compare_at_price_cents: None::<i64>,
        stock,
        sku: Some(format!("SKU-{slug}")),
        image_url: None::<String>,
        is_featured: false,
        is_active: true,
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn exports_csv_and_xlsx_for_products_customers_orders(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let category = make_category("gadgets").await;
    make_product(category.id, "blue-widget", 5_000, 10).await;

    let csv = app
        .get("/admin/import-export/export/products?format=csv")
        .acting_as(&admin)
        .await;
    csv.assert_ok().assert_see("blue-widget").assert_see("50.00");
    assert!(csv.header("content-disposition").unwrap().contains("products.csv"));

    let xlsx = app
        .get("/admin/import-export/export/products?format=xlsx")
        .acting_as(&admin)
        .await;
    xlsx.assert_ok();
    assert!(xlsx.header("content-disposition").unwrap().contains("products.xlsx"));
    // XLSX is a zip archive.
    assert!(xlsx.text().starts_with("PK"));

    app.get("/admin/import-export/export/customers?format=csv")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see(&customer.email);
    app.get("/admin/import-export/export/orders?format=csv")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("number");
    app.get("/admin/import-export/export/template?format=csv")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("category_slug");
    app.get("/admin/import-export/export/nope?format=csv")
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.get("/admin/import-export").acting_as(&admin).await.assert_ok();
    app.get("/admin/import-export")
        .acting_as(&customer)
        .await
        .assert_forbidden();
    app.get("/admin/import-export/export/products")
        .acting_as(&customer)
        .await
        .assert_forbidden();
}

const IMPORT_CSV: &str = "name,slug,sku,category_slug,brand_slug,product_type,description,price,compare_at_price,stock,weight_grams,is_featured,is_active,image_url,meta_title,meta_description\n\
Existing Widget,existing-widget,SKU-existing,gadgets,,simple,Updated row,12.50,,7,100,false,true,,,\n\
New Widget,new-widget,SKU-new,gadgets,,simple,Fresh row,9.99,14.99,3,50,true,true,,,\n\
Duplicate Widget,new-widget,SKU-dup,gadgets,,simple,Dup slug,1.00,,1,,false,true,,,\n\
Bad Price,bad-price,SKU-bad,gadgets,,simple,Nope,not-a-price,,1,,false,true,,,\n\
Ghost Category,ghost,ghost-sku,missing-cat,,simple,Nope,1.00,,1,,false,true,,,\n";

#[laravel::test]
async fn product_import_dry_run_then_real_run_with_report(app: Application) {
    let admin = make_user("admin").await;
    let category = make_category("gadgets").await;
    let existing = make_product(category.id, "existing-widget", 1_000, 2).await;

    // Dry run: counts computed, nothing written.
    app.post("/admin/import-export/import")
        .acting_as(&admin)
        .attach(
            "file",
            Attachment::from_data(IMPORT_CSV.as_bytes().to_vec(), "products.csv"),
        )
        .form([("dry_run", "true")])
        .await
        .assert_redirect_to("/admin/import-export");
    let dry = ImportRun::query()
        .order_by(ImportRun::id.desc())
        .first()
        .await
        .unwrap()
        .unwrap();
    assert!(dry.dry_run);
    assert_eq!(dry.status, "completed");
    assert_eq!(
        (
            dry.total_rows,
            dry.created_count,
            dry.updated_count,
            dry.skipped_count,
            dry.error_count
        ),
        (5, 1, 1, 1, 2)
    );
    assert!(
        Product::query()
            .filter(Product::slug.eq("new-widget".to_string()))
            .first()
            .await
            .unwrap()
            .is_none()
    );
    let unchanged = Product::find(existing.id).await.unwrap().unwrap();
    assert_eq!(unchanged.price_cents, 1_000);

    // Real run.
    app.post("/admin/import-export/import")
        .acting_as(&admin)
        .attach(
            "file",
            Attachment::from_data(IMPORT_CSV.as_bytes().to_vec(), "products.csv"),
        )
        .await
        .assert_redirect_to("/admin/import-export");
    let run = ImportRun::query()
        .order_by(ImportRun::id.desc())
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (run.created_count, run.updated_count, run.skipped_count, run.error_count),
        (1, 1, 1, 2)
    );
    let report: Vec<serde_json::Value> = serde_json::from_str(run.report.as_deref().unwrap()).unwrap();
    assert_eq!(report.len(), 5);
    assert!(
        report
            .iter()
            .any(|row| row["status"] == "error" && row["message"].as_str().unwrap().contains("invalid price"))
    );
    assert!(report.iter().any(|row| row["status"] == "skipped"));

    let updated = Product::find(existing.id).await.unwrap().unwrap();
    assert_eq!(updated.price_cents, 1_250);
    assert_eq!(updated.stock, 7, "stock mirror follows inventory");
    let created = Product::query()
        .filter(Product::slug.eq("new-widget".to_string()))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(created.price_cents, 999);
    assert_eq!(created.stock, 3);
    assert!(created.is_featured);

    // XLSX import shares the reader.
    let sheet = operations::spreadsheet(
        "products",
        operations::PRODUCT_EXPORT_HEADINGS,
        vec![vec![
            "Xlsx Widget".into(),
            "xlsx-widget".into(),
            "SKU-xlsx".into(),
            "gadgets".into(),
            "".into(),
            "simple".into(),
            "".into(),
            "3.25".into(),
            "".into(),
            "4".into(),
            "".into(),
            "false".into(),
            "true".into(),
            "".into(),
            "".into(),
            "".into(),
        ]],
    );
    let bytes = operations::spreadsheet_bytes(&sheet, "xlsx").unwrap();
    app.post("/admin/import-export/import")
        .acting_as(&admin)
        .attach("file", Attachment::from_data(bytes, "products.xlsx"))
        .await
        .assert_redirect_to("/admin/import-export");
    let xlsx_product = Product::query()
        .filter(Product::slug.eq("xlsx-widget".to_string()))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(xlsx_product.price_cents, 325);
    assert_eq!(xlsx_product.stock, 4);

    // Wrong extension is a validation error, not a crash.
    app.post("/admin/import-export/import")
        .acting_as(&admin)
        .attach("file", Attachment::from_data(b"hello".to_vec(), "notes.txt"))
        .await
        .assert_invalid(&["file"]);
}

#[laravel::test]
async fn large_product_import_is_queued(app: Application) {
    let admin = make_user("admin").await;
    make_category("gadgets").await;
    let queue = queue::fake();

    let mut csv = String::from("name,slug,category_slug,price,stock\n");
    for i in 0..501 {
        csv.push_str(&format!("Bulk {i},bulk-{i},gadgets,1.00,1\n"));
    }
    app.post("/admin/import-export/import")
        .acting_as(&admin)
        .attach("file", Attachment::from_data(csv.into_bytes(), "bulk.csv"))
        .await
        .assert_redirect_to("/admin/import-export");

    queue.assert_pushed_times::<ImportProducts>(1);
    let run = ImportRun::query()
        .order_by(ImportRun::id.desc())
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(run.status, "queued");
    let stored = run.stored_path.clone().expect("queued import keeps the upload");
    assert_eq!(
        Product::query().count().await.unwrap(),
        0,
        "queued import has not run yet"
    );

    // Running the job completes the import and removes the upload.
    ImportProducts { import_run_id: run.id }.handle().await.unwrap();
    let done = ImportRun::find(run.id).await.unwrap().unwrap();
    assert_eq!(done.status, "completed");
    assert_eq!(done.created_count, 501);
    assert!(done.stored_path.is_none());
    assert!(laravel::storage::missing(&stored).await.unwrap());
}

#[laravel::test]
async fn reports_match_seeded_orders_and_export_csv(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let category = make_category("gadgets").await;
    let product = make_product(category.id, "blue-widget", 5_000, 10).await;
    create!(Coupon {
        code: "SAVE10".to_string(),
        kind: "percent".to_string(),
        value: 10_i64,
        min_order_cents: 0_i64,
        usage_limit: None::<i64>,
        used_count: 1_i64,
        is_active: true,
        starts_at: None,
        ends_at: None,
    })
    .await
    .unwrap();
    let order = create!(Order {
        number: "ORD-RPT-1".to_string(),
        user_id: Some(customer.id),
        customer_name: customer.name.clone(),
        customer_email: customer.email.clone(),
        status: "processing".to_string(),
        payment_status: "paid".to_string(),
        currency: "USD".to_string(),
        subtotal_cents: 10_000_i64,
        shipping_cents: 500_i64,
        total_cents: 10_400_i64,
        shipping_address: None::<String>,
        stripe_checkout_session_id: None::<String>,
        stripe_payment_intent_id: None::<String>,
        coupon_code: Some("SAVE10".to_string()),
        discount_cents: 1_000_i64,
        tax_cents: 900_i64,
        paid_at: None,
        confirmation_sent_at: None,
        notes: None::<String>,
    })
    .await
    .unwrap();
    create!(OrderItem {
        order_id: order.id,
        product_id: Some(product.id),
        product_name: product.name.clone(),
        variant_id: None::<i64>,
        variant_name: None::<String>,
        sku: None::<String>,
        quantity: 2_i64,
        unit_price_cents: 5_000_i64,
        line_total_cents: 10_000_i64,
        tax_cents: 900_i64,
        tax_rate_basis_points: Some(900_i64),
    })
    .await
    .unwrap();
    create!(SearchTerm {
        term: "widget".to_string(),
        searches: 12_i64,
        zero_result_searches: 2_i64,
        last_results_count: 3_i64,
        last_searched_at: Some(laravel::now().timestamp()),
    })
    .await
    .unwrap();

    let filter = ReportFilter::default();
    let by_product = operations::report("sales_by_product", &filter).await.unwrap();
    assert_eq!(by_product.rows[0][1], "2");
    assert_eq!(by_product.rows[0][2], "100.00");
    let by_category = operations::report("sales_by_category", &filter).await.unwrap();
    assert_eq!(by_category.rows[0][0], "Category gadgets");
    let tax = operations::report("tax", &filter).await.unwrap();
    assert_eq!(tax.rows[0], vec!["9.00%".to_string(), "100.00".into(), "9.00".into()]);
    let coupons = operations::report("coupon_usage", &filter).await.unwrap();
    assert_eq!(coupons.rows[0][2], "1");
    assert_eq!(coupons.rows[0][4], "10.00");
    let top = operations::report("customers_top", &filter).await.unwrap();
    assert_eq!(top.rows[0][3], "104.00");
    let searches = operations::report("search_terms", &filter).await.unwrap();
    assert_eq!(searches.rows[0][0], "widget");
    for key in [
        "sales_by_period",
        "sales_by_channel",
        "shipping",
        "refunds",
        "customers_new",
        "abandoned_carts",
        "low_stock",
    ] {
        assert!(operations::report(key, &filter).await.is_some(), "{key}");
    }
    assert!(operations::report("nope", &filter).await.is_none());

    // Date filter excludes the order.
    let future = ReportFilter {
        from: Some("2999-01-01".into()),
        to: None,
        channel_id: None,
    };
    let empty = operations::report("sales_by_product", &future).await.unwrap();
    assert!(empty.rows.is_empty());

    app.get("/admin/reports?report=sales_by_product")
        .acting_as(&admin)
        .await
        .assert_ok();
    app.get("/admin/reports/sales_by_product/export")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("100.00");
    app.get("/admin/reports").acting_as(&customer).await.assert_forbidden();
    // Dashboard carries the sales series for the chart.
    app.get("/admin").acting_as(&admin).await.assert_ok();
}

#[laravel::test]
async fn roles_grant_staff_sections_and_nothing_more(app: Application) {
    let admin = make_user("admin").await;
    let staff = make_user("customer").await;

    app.get("/admin/roles").acting_as(&staff).await.assert_forbidden();
    app.get("/admin/reports").acting_as(&staff).await.assert_forbidden();

    app.post("/admin/roles")
        .acting_as(&admin)
        .json(json!({ "name": "Support", "permissions": ["reports.view", "orders.manage"] }))
        .await
        .assert_redirect_to("/admin/roles");
    app.post("/admin/roles/assign")
        .acting_as(&admin)
        .json(json!({ "user_id": staff.id, "role": "support", "revoke": false }))
        .await
        .assert_redirect_to("/admin/roles");

    // Allowed sections open; everything else stays shut.
    app.get("/admin").acting_as(&staff).await.assert_ok();
    app.get("/admin/reports").acting_as(&staff).await.assert_ok();
    app.get("/admin/orders").acting_as(&staff).await.assert_ok();
    app.get("/admin/notifications")
        .acting_as(&staff)
        .await
        .assert_redirect_to("/admin");
    app.get("/admin/products").acting_as(&staff).await.assert_forbidden();
    app.get("/admin/roles").acting_as(&staff).await.assert_forbidden();
    app.get("/admin/ops").acting_as(&staff).await.assert_forbidden();
    app.get("/admin/import-export")
        .acting_as(&staff)
        .await
        .assert_forbidden();
    app.get("/admin/audit-log").acting_as(&staff).await.assert_forbidden();
    app.get("/admin/settings").acting_as(&staff).await.assert_forbidden();

    // Removing the permission closes the section again.
    app.post("/admin/roles/support")
        .acting_as(&admin)
        .json(json!({ "name": "support", "permissions": ["orders.manage"] }))
        .await
        .assert_redirect_to("/admin/roles");
    app.get("/admin/reports").acting_as(&staff).await.assert_forbidden();
    app.get("/admin/orders").acting_as(&staff).await.assert_ok();

    // Built-in admin role cannot be deleted; custom role can.
    app.delete("/admin/roles/admin")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/roles");
    app.get("/admin/roles")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("admin");
    app.delete("/admin/roles/support")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/roles");
    app.get("/admin/orders").acting_as(&staff).await.assert_forbidden();
}

#[laravel::test]
async fn admin_notifications_center_read_state_is_personal(app: Application) {
    let admin = make_user("admin").await;
    let other = make_user("admin").await;
    let customer = make_user("customer").await;

    operations::notify_admins(
        "new_order",
        "New order ORD-1",
        "customer@example.com placed an order.",
        Some("/admin/orders/1"),
        Some("new_order:1"),
        Some("orders.manage"),
    )
    .await;
    // Dedupe: the same event does not notify twice.
    operations::notify_admins(
        "new_order",
        "New order ORD-1",
        "again",
        Some("/admin/orders/1"),
        Some("new_order:1"),
        Some("orders.manage"),
    )
    .await;
    assert_eq!(operations::unread_notification_count(admin.id).await, 1);
    assert_eq!(operations::unread_notification_count(other.id).await, 1);
    assert_eq!(operations::unread_notification_count(customer.id).await, 0);

    // The notifications page is gone; the dashboard queue covers it.
    app.get("/admin/notifications")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin");
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("unreadNotifications");
    app.get("/admin/notifications")
        .acting_as(&customer)
        .await
        .assert_forbidden();

    let mine = AdminNotification::query()
        .filter(AdminNotification::user_id.eq(admin.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    // Another admin cannot mark my notification read.
    app.post(format!("/admin/notifications/{}/read", mine.id))
        .acting_as(&other)
        .await
        .assert_redirect_to("/admin");
    assert_eq!(operations::unread_notification_count(admin.id).await, 1);

    app.post(format!("/admin/notifications/{}/read", mine.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin");
    assert_eq!(operations::unread_notification_count(admin.id).await, 0);
    assert_eq!(operations::unread_notification_count(other.id).await, 1);

    app.post("/admin/notifications/read-all")
        .acting_as(&other)
        .await
        .assert_redirect_to("/admin");
    assert_eq!(operations::unread_notification_count(other.id).await, 0);
}

#[laravel::test]
async fn audit_log_viewer_filters_entries(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let category = make_category("gadgets").await;
    make_product(category.id, "blue-widget", 5_000, 10).await;

    // Exporting writes an audit entry.
    app.get("/admin/import-export/export/products?format=csv")
        .acting_as(&admin)
        .await
        .assert_ok();

    app.get("/admin/audit-log?event=exported")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Exported products as csv");
    app.get(format!("/admin/audit-log?causer_id={}", customer.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_dont_see("Exported products as csv");
    app.get("/admin/audit-log?q=exported")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Exported products as csv");
    app.get("/admin/audit-log")
        .acting_as(&customer)
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn ops_backup_health_and_pulse_surfaces(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;

    app.get("/admin/ops").acting_as(&customer).await.assert_forbidden();
    app.get("/admin/ops")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("database");
    // Package health endpoint (statuses only without a token).
    app.get("/health").await.assert_ok();

    // Schedule setting round-trips.
    app.post("/admin/ops/backup-schedule")
        .acting_as(&admin)
        .json(json!({ "schedule": "weekly" }))
        .await
        .assert_redirect_to("/admin/ops?tab=backups");
    assert_eq!(
        app::models::StoreSetting::get_or("backup_schedule", "daily").await,
        "weekly"
    );
    app.post("/admin/ops/backup-schedule")
        .acting_as(&admin)
        .json(json!({ "schedule": "daily" }))
        .await
        .assert_redirect_to("/admin/ops?tab=backups");

    // Run a database-only backup, download it, delete it. The test
    // database lives in per-worker files; the backup service copies
    // the DATABASE_URL path, so make sure that file exists.
    let db_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("database/testing.sqlite");
    if !db_path.exists() {
        std::fs::write(&db_path, b"").unwrap();
    }
    let run_response = app
        .post("/admin/ops/backups")
        .acting_as(&admin)
        .json(json!({ "only_db": true }))
        .await;
    run_response.assert_redirect_to("/admin/ops?tab=backups");
    app.get("/admin/ops")
        .acting_as(&admin)
        .with_cookies_from(&run_response)
        .await
        .assert_ok()
        .assert_see("Backup created");
    let backup = laravel::resolve::<rupirate::backup::Backup>().await.unwrap();
    let files = backup.list();
    assert!(!files.is_empty(), "backup archive should be listed");
    let name = files[0].path.file_name().unwrap().to_string_lossy().to_string();
    assert!(name.ends_with(".zip"));

    let download = app
        .get(format!("/admin/ops/backups/{name}/download"))
        .acting_as(&admin)
        .await;
    download.assert_ok();
    assert!(download.text().starts_with("PK"));

    // Only listed archives are reachable; traversal names 404.
    app.get("/admin/ops/backups/..%2F..%2F.env/download")
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.get("/admin/ops/backups/not-a-backup.zip/download")
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.get(format!("/admin/ops/backups/{name}/download"))
        .acting_as(&customer)
        .await
        .assert_forbidden();

    app.delete(format!("/admin/ops/backups/{name}"))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/ops?tab=backups");
    assert!(backup.list().iter().all(|file| {
        file.path
            .file_name()
            .map(|n| n.to_string_lossy() != name)
            .unwrap_or(true)
    }));
    app.get(format!("/admin/ops/backups/{name}/download"))
        .acting_as(&admin)
        .await
        .assert_not_found();
}
