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

export type Product = {
    id: number;
    category_id: number;
    brand_id?: number | null;
    name: string;
    slug: string;
    description?: string | null;
    price_cents: number;
    compare_at_price_cents?: number | null;
    stock: number;
    sku?: string | null;
    image_url?: string | null;
    is_featured: boolean;
    is_active?: boolean;
    created_at?: string;
    category?: Category | null;
    brand?: Brand | null;
    images?: ProductImage[];
    attributes?: ProductAttribute[];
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

export type OrderStatus = 'pending' | 'processing' | 'shipped' | 'delivered' | 'cancelled';
export type PaymentStatus = 'unpaid' | 'paid' | 'refunded' | 'failed';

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
    quantity: number;
    unit_price_cents: number;
    line_total_cents: number;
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
    phone?: string | null;
    email_verified_at?: string | null;
    orders_count?: number;
    created_at?: string;
    updated_at?: string;
};

export type SharedProps = {
    name: string;
    status?: string | null;
    currency: string;
    freeShippingOverCents: number;
    shippingFlatCents: number;
    auth: { user: { id: number; name: string; email: string } | null };
    cart: { count: number };
};
