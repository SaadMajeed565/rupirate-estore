import { Head, Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import { inputClass, primaryButtonClass, secondaryButtonClass } from '../../components/admin/FormField';
import AccountLayout from '../../layouts/AccountLayout';
import { formatMoney } from '../../lib/money';

type Seller = {
    id: number;
    store_name: string;
    slug: string;
    description?: string | null;
    email?: string | null;
    phone?: string | null;
    logo_url?: string | null;
    payout_email?: string | null;
    status: string;
    commission_basis_points?: number | null;
    balance_cents: number;
    available_cents: number;
    lifetime_earned_cents: number;
    lifetime_paid_cents: number;
    rating_average: number;
    rating_count: number;
};
type Settings = { commission_basis_points: number; product_approval_required: boolean; min_payout_cents: number };
type SellerProduct = {
    id: number;
    category_id: number;
    name: string;
    slug: string;
    description?: string | null;
    price_cents: number;
    compare_at_price_cents?: number | null;
    stock: number;
    sku?: string | null;
    image_url?: string | null;
    is_active: boolean;
    approval_status: string;
};
type OrderRow = {
    id: number;
    number: string;
    customer_name: string;
    status: string;
    payment_status: string;
    fulfillment_status: string;
    currency: string;
    gross_cents: number;
    commission_cents: number;
    earning_cents: number;
    created_at?: string | null;
    items: {
        id: number;
        product_name: string;
        variant_name?: string | null;
        quantity: number;
        line_total_cents: number;
        commission_cents: number;
        earning_cents: number;
    }[];
    shipments: {
        id: number;
        number: string;
        status: string;
        carrier?: string | null;
        tracking_number?: string | null;
    }[];
};
type LedgerRow = {
    id: number;
    kind: string;
    order_id?: number | null;
    gross_cents: number;
    commission_cents: number;
    amount_cents: number;
    balance_after: number;
    note?: string | null;
    created_at?: string | null;
};
type Payout = {
    id: number;
    number: string;
    amount_cents: number;
    currency: string;
    status: string;
    method?: string | null;
    reference?: string | null;
    created_at?: string | null;
    paid_at?: string | null;
};
type Notification = {
    id: number;
    kind: string;
    title: string;
    body?: string | null;
    order_id?: number | null;
    read_at?: string | null;
    created_at?: string | null;
};

const card = 'rounded-[2px] border border-[var(--color-line)] bg-white px-6 py-5';

export default function SellerDashboard({
    seller,
    settings,
    products,
    categories,
    orders,
    ledger,
    payouts,
    notifications,
}: {
    seller: Seller;
    settings: Settings;
    products: SellerProduct[];
    categories: { id: number; name: string }[];
    orders: OrderRow[];
    ledger: LedgerRow[];
    payouts: Payout[];
    notifications: Notification[];
}) {
    const rate = seller.commission_basis_points ?? settings.commission_basis_points;
    const [editing, setEditing] = useState<SellerProduct | null>(null);
    const productForm = useForm({
        name: '',
        category_id: categories[0]?.id ?? 0,
        description: '',
        price_cents: 0,
        compare_at_price_cents: null as number | null,
        stock: 0,
        sku: '',
        image_url: '',
        is_active: true,
    });
    const profileForm = useForm({
        store_name: seller.store_name,
        description: seller.description ?? '',
        email: seller.email ?? '',
        phone: seller.phone ?? '',
        logo_url: seller.logo_url ?? '',
        payout_email: seller.payout_email ?? '',
    });
    const payoutForm = useForm({ amount_cents: 0, method: '' });
    const [tracking, setTracking] = useState<Record<number, { carrier: string; tracking_number: string }>>({});

    function startEdit(product: SellerProduct) {
        setEditing(product);
        productForm.setData({
            name: product.name,
            category_id: product.category_id,
            description: product.description ?? '',
            price_cents: product.price_cents,
            compare_at_price_cents: product.compare_at_price_cents ?? null,
            stock: product.stock,
            sku: product.sku ?? '',
            image_url: product.image_url ?? '',
            is_active: product.is_active,
        });
    }

    return (
        <AccountLayout title="Seller dashboard" active="seller">
            <Head title="Seller dashboard" />
            <div className="grid gap-6 sm:grid-cols-2 xl:grid-cols-4">
                <div className={card}>
                    <p className="text-[11px] tracking-[0.2em] text-[var(--color-muted)] uppercase">Balance</p>
                    <p className="mt-2 font-serif text-4xl tracking-tight">{formatMoney(seller.balance_cents)}</p>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Available for payout: {formatMoney(seller.available_cents)}
                    </p>
                </div>
                <div className={card}>
                    <p className="text-[11px] tracking-[0.2em] text-[var(--color-muted)] uppercase">Lifetime</p>
                    <p className="mt-2 text-sm leading-7 text-[var(--color-muted)]">
                        Earned {formatMoney(seller.lifetime_earned_cents)}
                        <br />
                        Paid out {formatMoney(seller.lifetime_paid_cents)}
                    </p>
                </div>
                <div className={card}>
                    <p className="text-[11px] tracking-[0.2em] text-[var(--color-muted)] uppercase">Your store</p>
                    <p className="mt-2 font-serif text-2xl tracking-tight">{seller.store_name}</p>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Commission {(rate / 100).toFixed(rate % 100 === 0 ? 0 : 2)}%
                        {seller.rating_count > 0 &&
                            ` · ★ ${seller.rating_average.toFixed(1)} (${seller.rating_count})`}
                    </p>
                    <Link
                        href={`/sellers/${seller.slug}`}
                        className="mt-2 inline-block text-sm text-[var(--color-moss)] underline underline-offset-4"
                    >
                        View storefront
                    </Link>
                </div>
                <div className={card}>
                    <p className="text-[11px] tracking-[0.2em] text-[var(--color-muted)] uppercase">Request payout</p>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Minimum {formatMoney(settings.min_payout_cents)}
                    </p>
                    <form
                        className="mt-3 grid gap-2"
                        onSubmit={(e) => {
                            e.preventDefault();
                            payoutForm.post('/seller/payouts');
                        }}
                    >
                        <input
                            className={inputClass}
                            type="number"
                            min={0}
                            step="0.01"
                            placeholder="Amount"
                            onChange={(e) =>
                                payoutForm.setData('amount_cents', Math.round(Number(e.target.value || 0) * 100))
                            }
                        />
                        <input
                            className={inputClass}
                            placeholder="Method (e.g. bank transfer)"
                            value={payoutForm.data.method}
                            onChange={(e) => payoutForm.setData('method', e.target.value)}
                        />
                        <button className={primaryButtonClass} disabled={payoutForm.processing}>
                            Request payout
                        </button>
                    </form>
                </div>
            </div>

            {notifications.length > 0 && (
                <div className={`${card} mt-6`}>
                    <div className="flex items-center justify-between">
                        <h2 className="font-serif text-2xl tracking-tight">Notifications</h2>
                        <button
                            className={secondaryButtonClass}
                            onClick={() => router.post('/seller/notifications/read-all')}
                        >
                            Mark all read
                        </button>
                    </div>
                    <ul className="mt-3 grid gap-2 text-sm">
                        {notifications.slice(0, 10).map((row) => (
                            <li key={row.id} className={row.read_at ? 'text-[var(--color-muted)]' : ''}>
                                <span className="font-medium">{row.title}</span>
                                {row.body && <span className="text-[var(--color-muted)]"> — {row.body}</span>}
                            </li>
                        ))}
                    </ul>
                </div>
            )}

            <div className={`${card} mt-6`}>
                <h2 className="font-serif text-2xl tracking-tight">Your orders</h2>
                <p className="mt-1 text-sm text-[var(--color-muted)]">
                    Only your items of each order are shown. Ship them here; the customer order status rolls up from
                    every seller.
                </p>
                <div className="mt-4 grid gap-4">
                    {orders.map((order) => (
                        <div key={order.id} className="border border-[var(--color-line)] px-4 py-4">
                            <div className="flex flex-wrap items-center justify-between gap-2 text-sm">
                                <span className="font-medium">
                                    {order.number} · {order.customer_name}
                                </span>
                                <span className="text-[var(--color-muted)]">
                                    {order.payment_status} · fulfillment: {order.fulfillment_status} · earning{' '}
                                    {formatMoney(order.earning_cents)} (commission{' '}
                                    {formatMoney(order.commission_cents)})
                                </span>
                            </div>
                            <ul className="mt-2 text-sm text-[var(--color-muted)]">
                                {order.items.map((item) => (
                                    <li key={item.id}>
                                        {item.quantity} × {item.product_name}
                                        {item.variant_name ? ` — ${item.variant_name}` : ''} ·{' '}
                                        {formatMoney(item.line_total_cents)}
                                    </li>
                                ))}
                            </ul>
                            {order.shipments.map((shipment) => (
                                <p key={shipment.id} className="mt-2 text-sm text-[var(--color-muted)]">
                                    {shipment.number}: {shipment.status}
                                    {shipment.carrier ? ` · ${shipment.carrier}` : ''}
                                    {shipment.tracking_number ? ` · ${shipment.tracking_number}` : ''}
                                    {shipment.status === 'shipped' && (
                                        <button
                                            className="ml-3 text-[var(--color-moss)] underline underline-offset-4"
                                            onClick={() =>
                                                router.post(`/seller/shipments/${shipment.id}`, {
                                                    status: 'delivered',
                                                })
                                            }
                                        >
                                            Mark delivered
                                        </button>
                                    )}
                                </p>
                            ))}
                            {order.fulfillment_status !== 'shipped' &&
                                order.fulfillment_status !== 'delivered' &&
                                order.status !== 'cancelled' && (
                                    <form
                                        className="mt-3 flex flex-wrap gap-2"
                                        onSubmit={(e) => {
                                            e.preventDefault();
                                            router.post(`/seller/orders/${order.id}/ship`, {
                                                carrier: tracking[order.id]?.carrier ?? '',
                                                tracking_number: tracking[order.id]?.tracking_number ?? '',
                                                items: [],
                                            });
                                        }}
                                    >
                                        <input
                                            className={`${inputClass} max-w-44`}
                                            placeholder="Carrier"
                                            value={tracking[order.id]?.carrier ?? ''}
                                            onChange={(e) =>
                                                setTracking((prev) => ({
                                                    ...prev,
                                                    [order.id]: {
                                                        carrier: e.target.value,
                                                        tracking_number: prev[order.id]?.tracking_number ?? '',
                                                    },
                                                }))
                                            }
                                        />
                                        <input
                                            className={`${inputClass} max-w-56`}
                                            placeholder="Tracking number"
                                            value={tracking[order.id]?.tracking_number ?? ''}
                                            onChange={(e) =>
                                                setTracking((prev) => ({
                                                    ...prev,
                                                    [order.id]: {
                                                        carrier: prev[order.id]?.carrier ?? '',
                                                        tracking_number: e.target.value,
                                                    },
                                                }))
                                            }
                                        />
                                        <button className={primaryButtonClass}>Ship my items</button>
                                    </form>
                                )}
                        </div>
                    ))}
                    {orders.length === 0 && (
                        <p className="text-sm text-[var(--color-muted)]">No orders yet — paid orders land here.</p>
                    )}
                </div>
            </div>

            <div className={`${card} mt-6`}>
                <h2 className="font-serif text-2xl tracking-tight">Your products</h2>
                {settings.product_approval_required && (
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        New and edited products need store approval before they go live.
                    </p>
                )}
                <ul className="mt-4 grid gap-2 text-sm">
                    {products.map((product) => (
                        <li
                            key={product.id}
                            className="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--color-line)] py-3 first:border-t-0"
                        >
                            <span>
                                <span className="font-medium">{product.name}</span>{' '}
                                <span className="text-[var(--color-muted)]">
                                    {formatMoney(product.price_cents)} · stock {product.stock} ·{' '}
                                    {product.approval_status}
                                    {product.is_active ? '' : ' · hidden'}
                                </span>
                            </span>
                            <span className="flex gap-2">
                                <button className={secondaryButtonClass} onClick={() => startEdit(product)}>
                                    Edit
                                </button>
                                <button
                                    className={secondaryButtonClass}
                                    onClick={() => router.delete(`/seller/products/${product.id}`)}
                                >
                                    Remove
                                </button>
                            </span>
                        </li>
                    ))}
                    {products.length === 0 && <li className="text-[var(--color-muted)]">No products yet.</li>}
                </ul>
                <form
                    className="mt-6 grid gap-3 border-t border-[var(--color-line)] pt-6 sm:grid-cols-2"
                    onSubmit={(e) => {
                        e.preventDefault();
                        if (editing) {
                            productForm.post(`/seller/products/${editing.id}`, {
                                onSuccess: () => setEditing(null),
                            });
                        } else {
                            productForm.post('/seller/products');
                        }
                    }}
                >
                    <h3 className="font-serif text-xl tracking-tight sm:col-span-2">
                        {editing ? `Edit ${editing.name}` : 'Add a product'}
                    </h3>
                    <input
                        className={inputClass}
                        placeholder="Name"
                        required
                        value={productForm.data.name}
                        onChange={(e) => productForm.setData('name', e.target.value)}
                    />
                    <select
                        className={inputClass}
                        value={productForm.data.category_id}
                        onChange={(e) => productForm.setData('category_id', Number(e.target.value))}
                    >
                        {categories.map((category) => (
                            <option key={category.id} value={category.id}>
                                {category.name}
                            </option>
                        ))}
                    </select>
                    <textarea
                        className={`${inputClass} sm:col-span-2`}
                        placeholder="Description"
                        rows={3}
                        value={productForm.data.description}
                        onChange={(e) => productForm.setData('description', e.target.value)}
                    />
                    <input
                        className={inputClass}
                        type="number"
                        min={0}
                        step="0.01"
                        placeholder="Price"
                        value={productForm.data.price_cents / 100 || ''}
                        onChange={(e) =>
                            productForm.setData('price_cents', Math.round(Number(e.target.value || 0) * 100))
                        }
                    />
                    <input
                        className={inputClass}
                        type="number"
                        min={0}
                        placeholder="Stock"
                        value={productForm.data.stock || ''}
                        onChange={(e) => productForm.setData('stock', Number(e.target.value || 0))}
                    />
                    <input
                        className={inputClass}
                        placeholder="SKU"
                        value={productForm.data.sku}
                        onChange={(e) => productForm.setData('sku', e.target.value)}
                    />
                    <input
                        className={inputClass}
                        placeholder="Image URL"
                        value={productForm.data.image_url}
                        onChange={(e) => productForm.setData('image_url', e.target.value)}
                    />
                    <label className="flex items-center gap-2 text-sm text-[var(--color-muted)]">
                        <input
                            type="checkbox"
                            checked={productForm.data.is_active}
                            onChange={(e) => productForm.setData('is_active', e.target.checked)}
                        />
                        Active
                    </label>
                    <div className="flex gap-2">
                        <button className={primaryButtonClass} disabled={productForm.processing}>
                            {editing ? 'Save product' : 'Add product'}
                        </button>
                        {editing && (
                            <button type="button" className={secondaryButtonClass} onClick={() => setEditing(null)}>
                                Cancel edit
                            </button>
                        )}
                    </div>
                </form>
            </div>

            <div className="mt-6 grid gap-6 lg:grid-cols-2">
                <div className={card}>
                    <h2 className="font-serif text-2xl tracking-tight">Earnings ledger</h2>
                    <ul className="mt-3 grid gap-2 text-sm">
                        {ledger.map((row) => (
                            <li key={row.id} className="flex flex-wrap justify-between gap-2">
                                <span>
                                    <span className="font-medium capitalize">{row.kind}</span>
                                    {row.note && <span className="text-[var(--color-muted)]"> · {row.note}</span>}
                                </span>
                                <span className={row.amount_cents >= 0 ? 'text-[var(--color-moss)]' : 'text-[#b45443]'}>
                                    {row.amount_cents >= 0 ? '+' : ''}
                                    {formatMoney(row.amount_cents)}
                                    <span className="block text-right text-xs text-[var(--color-muted)]">
                                        Balance {formatMoney(row.balance_after)}
                                    </span>
                                </span>
                            </li>
                        ))}
                        {ledger.length === 0 && <li className="text-[var(--color-muted)]">No earnings yet.</li>}
                    </ul>
                </div>
                <div className={card}>
                    <h2 className="font-serif text-2xl tracking-tight">Payouts</h2>
                    <ul className="mt-3 grid gap-2 text-sm">
                        {payouts.map((payout) => (
                            <li key={payout.id} className="flex flex-wrap items-center justify-between gap-2">
                                <span>
                                    <span className="font-medium">{payout.number}</span>{' '}
                                    <span className="text-[var(--color-muted)]">
                                        {formatMoney(payout.amount_cents)} · {payout.status}
                                        {payout.reference ? ` · ${payout.reference}` : ''}
                                    </span>
                                </span>
                                {payout.status === 'requested' && (
                                    <button
                                        className={secondaryButtonClass}
                                        onClick={() => router.post(`/seller/payouts/${payout.id}/cancel`)}
                                    >
                                        Cancel
                                    </button>
                                )}
                            </li>
                        ))}
                        {payouts.length === 0 && <li className="text-[var(--color-muted)]">No payouts yet.</li>}
                    </ul>
                </div>
            </div>

            <form
                className={`${card} mt-6 grid gap-3 sm:grid-cols-2`}
                onSubmit={(e) => {
                    e.preventDefault();
                    profileForm.post('/seller/profile');
                }}
            >
                <h2 className="font-serif text-2xl tracking-tight sm:col-span-2">Store profile</h2>
                <input
                    className={inputClass}
                    placeholder="Store name"
                    required
                    value={profileForm.data.store_name}
                    onChange={(e) => profileForm.setData('store_name', e.target.value)}
                />
                <input
                    className={inputClass}
                    placeholder="Contact email"
                    value={profileForm.data.email}
                    onChange={(e) => profileForm.setData('email', e.target.value)}
                />
                <textarea
                    className={`${inputClass} sm:col-span-2`}
                    placeholder="About your store"
                    rows={3}
                    value={profileForm.data.description}
                    onChange={(e) => profileForm.setData('description', e.target.value)}
                />
                <input
                    className={inputClass}
                    placeholder="Phone"
                    value={profileForm.data.phone}
                    onChange={(e) => profileForm.setData('phone', e.target.value)}
                />
                <input
                    className={inputClass}
                    placeholder="Payout email"
                    value={profileForm.data.payout_email}
                    onChange={(e) => profileForm.setData('payout_email', e.target.value)}
                />
                <button className={`${primaryButtonClass} justify-self-start`} disabled={profileForm.processing}>
                    Save profile
                </button>
            </form>
        </AccountLayout>
    );
}
