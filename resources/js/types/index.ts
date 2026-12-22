export type Category = {
    id: number;
    parent_id?: number | null;
    name: string;
    slug: string;
    description?: string | null;
    image_url?: string | null;
    position?: number;
    is_active?: boolean;
    products_count?: number;
    created_at?: string;
};

export type Brand = {
    id: number;
    name: string;
    slug: string;
    description?: string | null;
    is_active?: boolean;
    products_count?: number;
    created_at?: string;
};

export type ProductImage = {
    id: number;
    product_id: number;
    url: string;
    position?: number;
};

export type ProductAttribute = {
    id: number;
    product_id: number;
    name: string;
    value: string;
    position?: number;
};

export type CatalogAttribute = {
    id: number;
    code: string;
    name: string;
    kind: string;
    is_configurable?: boolean;
    is_filterable?: boolean;
    is_required?: boolean;
    position?: number;
    options_count?: number;
    created_at?: string;
};

export type AttributeOption = {
    id: number;
    catalog_attribute_id: number;
    label: string;
    value: string;
    swatch?: string | null;
    position?: number;
};

export type AttributeFamily = {
    id: number;
    name: string;
    code: string;
    position?: number;
    attributes_count?: number;
    created_at?: string;
};

export type ProductVariant = {
    id: number;
    product_id: number;
    sku?: string | null;
    name: string;
    price_cents: number;
    compare_at_price_cents?: number | null;
    stock: number;
    image_url?: string | null;
    options?: string | null;
    is_active?: boolean;
    position?: number;
};

export type Product = {
    id: number;
    category_id: number;
    brand_id?: number | null;
    product_type?: string;
    attribute_family_id?: number | null;
    tax_category_id?: number | null;
    name: string;
    slug: string;
    description?: string | null;
    price_cents: number;
    compare_at_price_cents?: number | null;
    stock: number;
    sku?: string | null;
    image_url?: string | null;
    meta_title?: string | null;
    meta_description?: string | null;
    meta_keywords?: string | null;
    weight_grams?: number | null;
    low_stock_threshold?: number;
    backorder_policy?: string;
    is_featured: boolean;
    is_active?: boolean;
    seller_id?: number | null;
    approval_status?: string;
    created_at?: string;
    category?: Category | null;
    brand?: Brand | null;
    images?: ProductImage[];
    attributes?: ProductAttribute[];
    variants?: ProductVariant[];
};

export type PaginationLink = {
    url: string | null;
    label: string;
    active: boolean;
};

export type Paginator<T> = {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from: number | null;
    to: number | null;
    links: PaginationLink[];
    prev_page_url: string | null;
    next_page_url: string | null;
    path: string;
};

export type OrderStatus =
    | 'pending'
    | 'processing'
    | 'partially_shipped'
    | 'shipped'
    | 'delivered'
    | 'completed'
    | 'cancelled';
export type PaymentStatus = 'unpaid' | 'paid' | 'partially_refunded' | 'refunded' | 'failed';

export type Order = {
    id: number;
    number: string;
    user_id?: number | null;
    customer_name: string;
    customer_email: string;
    status: OrderStatus;
    payment_status: PaymentStatus;
    currency?: string;
    subtotal_cents: number;
    shipping_cents: number;
    discount_cents?: number;
    rule_discount_cents?: number;
    tax_cents?: number;
    tax_inclusive?: boolean;
    display_currency?: string | null;
    exchange_rate?: string | null;
    display_subtotal_cents?: number | null;
    display_tax_cents?: number | null;
    display_total_cents?: number | null;
    channel_id?: number | null;
    locale_code?: string | null;
    shipping_method_code?: string | null;
    shipping_method_title?: string | null;
    payment_method_code?: string | null;
    payment_method_title?: string | null;
    total_cents: number;
    shipping_address?: string | null;
    stripe_checkout_session_id?: string | null;
    stripe_payment_intent_id?: string | null;
    coupon_code?: string | null;
    paid_at?: string | null;
    stock_released?: boolean;
    confirmation_sent_at?: string | null;
    notes?: string | null;
    created_at?: string;
    updated_at?: string;
};

export type OrderItem = {
    id: number;
    order_id?: number;
    product_id?: number | null;
    product_name: string;
    variant_id?: number | null;
    variant_name?: string | null;
    sku?: string | null;
    quantity: number;
    unit_price_cents: number;
    line_total_cents: number;
    tax_cents?: number;
    tax_rate_basis_points?: number | null;
};

export type Coupon = {
    id: number;
    code: string;
    kind: 'percent' | 'fixed';
    value: number;
    min_order_cents: number;
    usage_limit?: number | null;
    used_count: number;
    is_active: boolean;
    starts_at?: string | null;
    ends_at?: string | null;
    created_at?: string;
};

export type Customer = {
    id: number;
    name: string;
    email: string;
    role: string;
    customer_group_id?: number | null;
    phone?: string | null;
    email_verified_at?: string | null;
    orders_count?: number;
    created_at?: string;
    updated_at?: string;
};

export type Channel = {
    id: number;
    name: string;
    code: string;
    hostname?: string | null;
    default_locale_code?: string | null;
    default_currency_code?: string | null;
    root_category_id?: number | null;
    is_default?: boolean;
    is_active?: boolean;
    created_at?: string;
};

export type StoreLocale = {
    id: number;
    code: string;
    name: string;
    direction: string;
    is_default?: boolean;
    is_active?: boolean;
    position?: number;
};

export type StoreCurrency = {
    id: number;
    code: string;
    name: string;
    symbol: string;
    exchange_rate: string;
    is_base?: boolean;
    is_active?: boolean;
    position?: number;
};

export type TaxCategory = {
    id: number;
    name: string;
    code: string;
    description?: string | null;
};

export type TaxRate = {
    id: number;
    tax_category_id: number;
    name: string;
    percent_basis_points: number;
    country?: string | null;
    state?: string | null;
    postcode?: string | null;
    is_active?: boolean;
    position?: number;
};

export type Translation = {
    id?: number;
    locale_code: string;
    name?: string | null;
    description?: string | null;
};

export type StoreTheme = {
    code: string;
    name: string;
    headings: 'serif' | 'sans';
    radius: string;
    preview: boolean;
    logoText: string | null;
    announcement: string | null;
    tokens: {
        ink: string;
        muted: string;
        paper: string;
        sand: string;
        line: string;
        moss: string;
        mossDark: string;
        clay: string;
        surface: string;
        panel: string;
        canvas: string;
    };
};

export type SharedProps = {
    name: string;
    status?: string | null;
    currency: string;
    baseCurrency: string;
    exchangeRate: number;
    channel: { id: number; name: string; code: string } | null;
    locale: string;
    direction: string;
    locales: { code: string; name: string; direction: string }[];
    currencies: { code: string; name: string; symbol: string }[];
    freeShippingOverCents: number | null;
    auth: { user: { id: number; name: string; email: string } | null };
    cart: { count: number };
    compareCount: number;
    cookieConsent: { set: boolean; analytics: boolean; marketing: boolean };
    footerPages?: { slug: string; title: string }[];
    navCategories?: { name: string; slug: string }[];
    giftCardSlug?: string | null;
    accountNav?: {
        company: boolean;
        companyRole: string | null;
        sellerStatus: string | null;
        quoteCount: number;
    } | null;
    adminBadges?: Record<string, number> | null;
    theme?: StoreTheme;
};

export type ProductRelation = {
    id: number;
    product_id: number;
    related_product_id: number;
    kind: 'related' | 'up_sell' | 'cross_sell';
    position?: number;
};

export type ProductComponent = {
    id: number;
    product_id: number;
    component_product_id: number;
    kind: 'grouped' | 'bundle';
    quantity: number;
    is_required?: boolean;
    position?: number;
};

export type ProductDownload = {
    id: number;
    product_id: number;
    name: string;
    url: string;
    downloads_limit?: number | null;
    position?: number;
};

export type ProductOption = {
    id: number;
    name: string;
    slug: string;
    product_type?: string;
    price_cents: number;
    stock: number;
};

export type ConfigurableAttribute = {
    id: number;
    code: string;
    name: string;
    options: { id: number; label: string; value: string }[];
};

export type DownloadEntitlement = {
    id: number;
    name: string;
    url: string;
    downloads_limit?: number | null;
    downloads_used: number;
    remaining?: number | null;
    order_id: number;
    created_at?: string;
};

export type ShippingZone = {
    id: number;
    name: string;
    code: string;
    is_active?: boolean;
    position?: number;
};

export type ShippingZoneRegion = {
    id: number;
    shipping_zone_id: number;
    country?: string | null;
    state?: string | null;
    postcode_from?: string | null;
    postcode_to?: string | null;
};

export type ShippingMethod = {
    id: number;
    code: string;
    title: string;
    description?: string | null;
    kind: 'flat' | 'free' | 'weight' | 'per_item' | 'pickup';
    shipping_zone_id?: number | null;
    amount_cents: number;
    per_item_cents?: number;
    min_order_cents?: number | null;
    max_order_cents?: number | null;
    is_active?: boolean;
    position?: number;
};

export type ShippingRateTier = {
    id: number;
    shipping_method_id: number;
    min_weight_grams: number;
    max_weight_grams?: number | null;
    amount_cents: number;
    position?: number;
};

export type PaymentMethod = {
    id: number;
    code: string;
    title: string;
    description?: string | null;
    instructions?: string | null;
    kind: 'stripe' | 'manual' | 'cod' | 'paddle';
    is_enabled?: boolean;
    position?: number;
};

export type ShippingQuote = {
    code: string;
    title: string;
    description?: string | null;
    kind: string;
    amount_cents: number;
};

export type CheckoutPaymentMethod = {
    code: string;
    title: string;
    description?: string | null;
    instructions?: string | null;
    kind: string;
};

export type InventorySource = {
    id: number;
    name: string;
    code: string;
    address?: string | null;
    country?: string | null;
    priority: number;
    is_default: boolean;
    is_active: boolean;
    created_at?: string;
};

export type StockMovement = {
    id: number;
    inventory_item_id?: number | null;
    inventory_source_id?: number | null;
    product_id?: number | null;
    variant_id?: number | null;
    order_id?: number | null;
    kind: string;
    quantity: number;
    reason?: string | null;
    created_at?: string;
};

export type Invoice = {
    id: number;
    order_id: number;
    number: string;
    status: string;
    currency: string;
    subtotal_cents: number;
    discount_cents: number;
    shipping_cents: number;
    tax_cents: number;
    tax_inclusive: boolean;
    total_cents: number;
    paid_cents: number;
    refunded_cents: number;
    issued_at?: string | null;
    paid_at?: string | null;
    emailed_at?: string | null;
    created_at?: string;
};

export type InvoiceItem = {
    id: number;
    invoice_id: number;
    order_item_id?: number | null;
    name: string;
    sku?: string | null;
    quantity: number;
    unit_price_cents: number;
    line_total_cents: number;
    tax_cents: number;
};

export type Shipment = {
    id: number;
    order_id: number;
    number: string;
    status: string;
    carrier?: string | null;
    tracking_number?: string | null;
    shipped_at?: string | null;
    delivered_at?: string | null;
    notes?: string | null;
    created_at?: string;
};

export type ShipmentItem = { id: number; shipment_id: number; order_item_id: number; quantity: number };

export type Refund = {
    id: number;
    order_id: number;
    invoice_id?: number | null;
    return_request_id?: number | null;
    number: string;
    status: string;
    amount_cents: number;
    shipping_cents: number;
    tax_cents: number;
    currency: string;
    reason?: string | null;
    method_title?: string | null;
    gateway?: string | null;
    gateway_id?: string | null;
    gateway_status?: string | null;
    restocked: boolean;
    created_at?: string;
};

export type PaymentTransaction = {
    id: number;
    order_id: number;
    invoice_id?: number | null;
    refund_id?: number | null;
    kind: string;
    method_title?: string | null;
    gateway?: string | null;
    gateway_id?: string | null;
    amount_cents: number;
    currency: string;
    status: string;
    note?: string | null;
    created_at?: string;
};

export type OrderHistory = {
    id: number;
    order_id: number;
    user_id?: number | null;
    kind: string;
    status?: string | null;
    payment_status?: string | null;
    comment?: string | null;
    customer_visible: boolean;
    created_at?: string;
};

export type ReturnRequest = {
    id: number;
    order_id: number;
    number: string;
    status: string;
    reason: string;
    admin_note?: string | null;
    refund_id?: number | null;
    inventory_source_id?: number | null;
    restocked: boolean;
    created_at?: string;
};

export type ReturnItem = {
    id: number;
    return_request_id: number;
    order_item_id: number;
    quantity: number;
    reason?: string | null;
};

export type SalesWorkspace = {
    invoices: Invoice[];
    invoiceItems: InvoiceItem[];
    shipments: Shipment[];
    shipmentItems: ShipmentItem[];
    refunds: Refund[];
    transactions: PaymentTransaction[];
    history: OrderHistory[];
    returns: ReturnRequest[];
    returnItems: ReturnItem[];
    inventorySources: { id: number; name: string; code: string }[];
};

export type RatingSummary = { average: number; count: number };

export type CustomerGroup = {
    id: number;
    name: string;
    code: string;
    description?: string | null;
    is_default: boolean;
    position: number;
    members_count?: number;
    prices_count?: number;
    created_at?: string;
};

export type GroupPriceRule = {
    product_id: number;
    kind: 'percent' | 'fixed';
    percent_off: number;
    price_cents: number;
};

export type ProductReview = {
    id: number;
    product_id: number;
    product_name?: string | null;
    product_slug?: string | null;
    author_name: string;
    rating: number;
    title?: string | null;
    body: string;
    status: string;
    is_verified_purchase: boolean;
    helpful_count: number;
    created_at?: string;
};

export type Address = {
    id: number;
    user_id: number;
    label?: string | null;
    name: string;
    phone?: string | null;
    line1: string;
    line2?: string | null;
    city: string;
    state?: string | null;
    postal_code: string;
    country: string;
    is_default_shipping: boolean;
    is_default_billing: boolean;
};

export type WishlistEntry = {
    id: number;
    product: Product;
    variant: ProductVariant | null;
    created_at?: string;
};

export type CompareEntry = {
    id: number;
    product: Product;
    rating: RatingSummary;
};

export type DeletionRequest = {
    id: number;
    user_id: number;
    customer_name?: string | null;
    customer_email?: string | null;
    reason?: string | null;
    status: string;
    created_at?: string;
    reviewed_at?: string | null;
};

export type AppliedRule = {
    rule_id: number;
    name: string;
    kind: string;
    action_kind: string;
    discount_cents: number;
    free_shipping: boolean;
};

export type PriceRule = {
    id: number;
    kind: 'catalog' | 'cart';
    name: string;
    description?: string | null;
    priority: number;
    stop_processing: boolean;
    is_active: boolean;
    starts_at?: string | null;
    ends_at?: string | null;
    category_id?: number | null;
    product_id?: number | null;
    customer_group_id?: number | null;
    min_subtotal_cents: number;
    min_quantity: number;
    action_kind: string;
    action_value: number;
    buy_quantity: number;
    get_quantity: number;
    get_product_id?: number | null;
    created_at?: string;
};

export type CmsPage = {
    id: number;
    slug: string;
    title: string;
    lead?: string | null;
    body: string;
    meta_title?: string | null;
    meta_description?: string | null;
    meta_keywords?: string | null;
    channel_id?: number | null;
    locale_code?: string | null;
    is_active: boolean;
    show_in_footer: boolean;
    position: number;
    created_at?: string;
};

export type CmsBlock = {
    id: number;
    code: string;
    title: string;
    content: string;
    channel_id?: number | null;
    locale_code?: string | null;
    is_active: boolean;
    position: number;
    created_at?: string;
};

export type Banner = {
    id: number;
    title: string;
    subtitle?: string | null;
    image_url?: string | null;
    link_url?: string | null;
    button_text?: string | null;
    channel_id?: number | null;
    locale_code?: string | null;
    is_active: boolean;
    starts_at?: string | null;
    ends_at?: string | null;
    position: number;
    created_at?: string;
};

export type NewsletterSubscriber = {
    id: number;
    email: string;
    name?: string | null;
    status: 'pending' | 'subscribed' | 'unsubscribed';
    source?: string | null;
    subscribed_at?: string | null;
    unsubscribed_at?: string | null;
    created_at?: string;
};

export type NewsletterCampaign = {
    id: number;
    subject: string;
    body: string;
    status: 'draft' | 'queued' | 'sending' | 'sent';
    scheduled_at?: string | null;
    sent_at?: string | null;
    recipient_count: number;
    open_count: number;
    click_count: number;
    created_at?: string;
};

export type SearchTerm = {
    id: number;
    term: string;
    searches: number;
    zero_result_searches: number;
    last_results_count: number;
    last_searched_at?: string | null;
};

export type SearchSynonym = {
    id: number;
    term: string;
    synonyms?: string | null;
    redirect_url?: string | null;
    is_active: boolean;
};

export type UrlRewrite = {
    id: number;
    source_path: string;
    target_path: string;
    status_code: number;
    is_active: boolean;
    hits: number;
    created_at?: string;
};

export type MarketingLookups = {
    categories: { id: number; name: string }[];
    products: { id: number; name: string }[];
    customerGroups: { id: number; name: string }[];
    channels: { id: number; name: string }[];
    locales: { code: string; name: string }[];
};

// Phase 6a extensions.
export type BookingSlot = {
    date: string;
    start_time: string;
    end_time: string;
    capacity: number;
    booked: number;
    remaining: number;
};

export type SubscriptionPlanOption = {
    id: number;
    name: string;
    interval_label: string;
    trial_days: number;
    discount_basis_points: number;
    price_cents: number;
};

export type GiftCardRow = {
    id: number;
    code: string;
    initial_amount_cents: number;
    balance_cents: number;
    currency: string;
    status: string;
    recipient_email?: string | null;
    expires_at?: string | null;
};
