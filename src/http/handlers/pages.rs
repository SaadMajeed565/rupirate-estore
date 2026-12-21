use laravel::inertia::{self, Page, props};

pub async fn about() -> Page {
    inertia::render(
        "Pages/Show",
        props! {
            "page.title" => "About",
            "page.lead" => "A modern store built with Laravel Rust.",
            "page.body" => "We curate everyday essentials with a focus on quality, calm design, and products that last. Our store is built as a fast, secure monolith powered by Laravel Rust and Inertia."
        },
    )
}

pub async fn contact() -> Page {
    inertia::render(
        "Pages/Show",
        props! {
            "page.title" => "Contact",
            "page.lead" => "We’re here to help.",
            "page.body" => "For order questions, returns, or product help, email support@ruststore.local. We usually reply within 1 business day."
        },
    )
}

pub async fn shipping_returns() -> Page {
    inertia::render(
        "Pages/Show",
        props! {
            "page.title" => "Shipping & Returns",
            "page.lead" => "Simple, transparent delivery.",
            "page.body" => "Orders over $75 ship free. Standard shipping is a flat rate for smaller orders. If something isn’t right, you can return unused items within 30 days of delivery."
        },
    )
}
