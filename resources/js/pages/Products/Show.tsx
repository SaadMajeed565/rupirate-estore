import { Link, router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { ProductCard } from '../../components/ProductCard';
import StoreLayout from '../../layouts/StoreLayout';
import { formatMoney } from '../../lib/money';
import type { Category, Product, ProductAttribute, ProductImage, ProductReview, ProductVariant, RatingSummary, SharedProps } from '../../types';

type ComponentEntry = {
    id: number;
    kind: string;
    quantity: number;
    is_required?: boolean;
    product: Product;
};

type BookingSlot = { date: string; start_time: string; end_time: string; capacity: number; booked: number; remaining: number };
type SubscriptionPlan = { id: number; name: string; interval_label: string; trial_days: number; discount_basis_points: number; price_cents: number };

type Props = {
    product: Product;
    category?: Category | null;
    images?: ProductImage[];
    attributes?: ProductAttribute[];
    variants?: ProductVariant[];
    components?: ComponentEntry[];
    downloadNames?: string[];
    availableStock?: number;
    relatedProducts: Product[];
    upSellProducts?: Product[];
    reviews?: ProductReview[];
    rating?: RatingSummary;
    inWishlist?: boolean;
    inCompare?: boolean;
    signedIn?: boolean;
    bookingSlots?: BookingSlot[];
    subscriptionPlans?: SubscriptionPlan[];
    seller?: { id: number; store_name: string; slug: string; rating_average: number; rating_count: number } | null;
};

export default function ProductShow({ product, category, images = [], attributes = [], variants = [], components = [], downloadNames = [], availableStock, relatedProducts, upSellProducts = [], reviews = [], rating, inWishlist = false, inCompare = false, signedIn = false, bookingSlots = [], subscriptionPlans = [], seller = null }: Props) {
    const { currency, exchangeRate } = usePage<SharedProps>().props;
    const isConfigurable = product.product_type === 'configurable';
    const isGrouped = product.product_type === 'grouped';
    const isBundle = product.product_type === 'bundle';
    const isVirtual = product.product_type === 'virtual';
    const isDownloadable = product.product_type === 'downloadable';
    const isBooking = product.product_type === 'booking';
    const isGiftCard = product.product_type === 'gift_card';
    const [selectedSlot, setSelectedSlot] = useState<string>('');
    const [selectedPlanId, setSelectedPlanId] = useState<number | null>(null);
    const [giftAmount, setGiftAmount] = useState('50');
    const [giftEmail, setGiftEmail] = useState('');
    const [giftName, setGiftName] = useState('');
    const [giftMessage, setGiftMessage] = useState('');
    const [giftDate, setGiftDate] = useState('');
    const [groupedQuantities, setGroupedQuantities] = useState<Record<number, number>>(() =>
        Object.fromEntries(components.map((component) => [component.product.id, component.quantity])),
    );
    const availableVariants = variants.filter((variant) => variant.is_active !== false);
    const [selectedVariantId, setSelectedVariantId] = useState<number | null>(
        availableVariants.find((variant) => variant.stock > 0)?.id ?? availableVariants[0]?.id ?? null,
    );
    const selectedVariant = availableVariants.find((variant) => variant.id === selectedVariantId) ?? null;
    const form = useForm({ product_id: product.id, variant_id: selectedVariantId, quantity: 1 });
    const reviewForm = useForm({ rating: 5, title: '', body: '' });
    const displayPrice = selectedVariant?.price_cents ?? product.price_cents;
    const displayCompareAt = selectedVariant?.compare_at_price_cents ?? product.compare_at_price_cents;
    const allowsBackorders = product.backorder_policy === 'allow' || product.backorder_policy === 'notify';
    const rawStock = isConfigurable
        ? (selectedVariant?.stock ?? 0)
        : product.product_type === 'bundle'
          ? Math.min(availableStock ?? 0, 999)
          : product.stock;
    const gallery = [selectedVariant?.image_url, product.image_url, ...images.map((i) => i.url)].filter((v, i, a): v is string => Boolean(v) && a.indexOf(v) === i);
    const image = gallery[0] || 'https://images.unsplash.com/photo-1523275335684-37898b6baf30?auto=format&fit=crop&w=1600&q=80';
    const onSale = !!displayCompareAt && displayCompareAt > displayPrice;

    function selectVariant(variant: ProductVariant) {
        setSelectedVariantId(variant.id);
        form.setData('variant_id', variant.id);
    }

    function addToCart() {
        if (isGrouped) {
            router.post('/cart', {
                product_id: product.id,
                quantity: 1,
                components: components.map((component) => ({
                    product_id: component.product.id,
                    quantity: groupedQuantities[component.product.id] ?? 0,
                })),
            });
            return;
        }
        if (isBooking || isGiftCard || selectedPlanId) {
            const [booking_date, booking_start_time] = selectedSlot.split('|');
            router.post('/cart', {
                product_id: product.id,
                variant_id: selectedVariantId,
                quantity: form.data.quantity,
                booking_date: isBooking ? booking_date : null,
                booking_start_time: isBooking ? booking_start_time : null,
                subscription_plan_id: selectedPlanId,
                gift_card_amount_cents: isGiftCard ? Math.round(Number(giftAmount) * 100) : null,
                gift_recipient_email: isGiftCard ? giftEmail : null,
                gift_recipient_name: isGiftCard ? giftName : null,
                gift_message: isGiftCard ? giftMessage : null,
                gift_deliver_date: isGiftCard && giftDate ? giftDate : null,
            });
            return;
        }
        form.post('/cart');
    }

    return (
        <StoreLayout>

            <div className="mx-auto max-w-7xl px-5 py-8 sm:px-8 sm:py-10">
                <div className="flex items-center gap-2 text-sm text-[var(--color-muted)]">
                    <Link href="/" className="hover:text-[var(--color-ink)]">
                        Home
                    </Link>
                    <span>/</span>
                    <Link href="/products" className="hover:text-[var(--color-ink)]">
                        Shop
                    </Link>
                    {category && (
                        <>
                            <span>/</span>
                            <Link
                                href={`/products?category=${encodeURIComponent(category.slug)}`}
                                className="hover:text-[var(--color-ink)]"
                            >
                                {category.name}
                            </Link>
                        </>
                    )}
                    <span>/</span>
                    <span className="text-[var(--color-ink)]">{product.name}</span>
                </div>

                <div className="mt-8 grid gap-10 lg:grid-cols-2 lg:gap-14">
                    <div>
                        <div className="overflow-hidden rounded-[2px] bg-[#ece7df]">
                            <img src={image} alt={product.name} className="aspect-[4/5] w-full object-cover" />
                        </div>
                        {gallery.length > 1 && (
                            <div className="mt-3 grid grid-cols-4 gap-3">
                                {gallery.map((url) => (
                                    <div key={url} className="overflow-hidden rounded-[2px] bg-[#ece7df]">
                                        <img src={url} alt={product.name} className="aspect-square w-full object-cover" />
                                    </div>
                                ))}
                            </div>
                        )}
                    </div>

                    <div className="lg:py-4">
                        <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                            {category?.name ?? 'Collection'}
                        </p>
                        <h1 className="mt-4 font-serif text-4xl tracking-tight text-[var(--color-ink)] sm:text-5xl">
                            {product.name}
                        </h1>
                        {seller && (
                            <p className="mt-3 text-sm text-[var(--color-muted)]">
                                Sold by{' '}
                                <Link
                                    href={`/sellers/${seller.slug}`}
                                    className="text-[var(--color-moss)] underline underline-offset-4"
                                >
                                    {seller.store_name}
                                </Link>
                                {seller.rating_count > 0 &&
                                    ` · ★ ${seller.rating_average.toFixed(1)} (${seller.rating_count} reviews)`}
                            </p>
                        )}

                        <div className="mt-6 flex items-center gap-3">
                            <p className="text-2xl text-[var(--color-ink)]">{formatMoney(displayPrice, currency, exchangeRate)}</p>
                            {onSale && (
                                <p className="text-base text-[var(--color-muted)] line-through">
                                    {formatMoney(displayCompareAt!, currency, exchangeRate)}
                                </p>
                            )}
                            {onSale && (
                                <span className="rounded-full bg-[#f6e9e6] px-3 py-1 text-xs font-medium text-[var(--color-clay)]">
                                    Save {formatMoney(displayCompareAt! - displayPrice, currency, exchangeRate)}
                                </span>
                            )}
                        </div>

                        <p className="mt-8 max-w-lg text-base leading-8 text-[var(--color-muted)]">
                            {product.description ||
                                'A thoughtfully made piece designed for everyday use. Quality materials, clean lines, and details that hold up over time.'}
                        </p>

                        {isConfigurable && (
                            <div className="mt-8">
                                <p className="text-sm font-medium text-[var(--color-ink)]">
                                    Choose an option{selectedVariant ? `: ${selectedVariant.name}` : ''}
                                </p>
                                {availableVariants.length === 0 ? (
                                    <p className="mt-3 text-sm text-[var(--color-clay)]">No options are available right now.</p>
                                ) : (
                                    <div className="mt-3 flex flex-wrap gap-2">
                                        {availableVariants.map((variant) => {
                                            const selected = variant.id === selectedVariantId;
                                            const unavailable = variant.stock <= 0 && !allowsBackorders;
                                            return (
                                                <button
                                                    key={variant.id}
                                                    type="button"
                                                    disabled={unavailable}
                                                    onClick={() => selectVariant(variant)}
                                                    className={`rounded-full border px-4 py-2 text-sm transition disabled:cursor-not-allowed disabled:opacity-40 ${
                                                        selected
                                                            ? 'border-[var(--color-moss)] bg-[var(--color-moss)] text-white'
                                                            : 'border-[var(--color-line)] bg-white text-[var(--color-ink)] hover:border-[var(--color-ink)]'
                                                    }`}
                                                >
                                                    {variant.name} · {formatMoney(variant.price_cents, currency, exchangeRate)}
                                                    {variant.stock <= 0 ? (allowsBackorders ? ' · Backorder' : ' · Out of stock') : ''}
                                                </button>
                                            );
                                        })}
                                    </div>
                                )}
                            </div>
                        )}

                        {isGrouped && (
                            <div className="mt-8 space-y-3">
                                <p className="text-sm font-medium text-[var(--color-ink)]">Choose your items</p>
                                {components.length === 0 && (
                                    <p className="text-sm text-[var(--color-clay)]">No items are available right now.</p>
                                )}
                                {components.map((component) => (
                                    <div key={component.id} className="flex items-center justify-between gap-4 rounded-[2px] border border-[var(--color-line)] bg-white px-4 py-3">
                                        <div>
                                            <Link href={`/products/${component.product.slug}`} className="text-sm font-medium hover:text-[var(--color-moss)]">
                                                {component.product.name}
                                            </Link>
                                            <p className="mt-0.5 text-xs text-[var(--color-muted)]">
                                                {formatMoney(component.product.price_cents, currency, exchangeRate)}
                                                {component.product.stock > 0 ? ` · ${component.product.stock} available` : ' · Out of stock'}
                                            </p>
                                        </div>
                                        <input
                                            type="number"
                                            min={0}
                                            max={component.product.stock}
                                            value={groupedQuantities[component.product.id] ?? 0}
                                            onChange={(e) =>
                                                setGroupedQuantities((quantities) => ({
                                                    ...quantities,
                                                    [component.product.id]: Math.max(0, Number(e.target.value) || 0),
                                                }))
                                            }
                                            className="w-20 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2 text-sm"
                                            aria-label={`Quantity for ${component.product.name}`}
                                        />
                                    </div>
                                ))}
                            </div>
                        )}

                        {isBundle && components.length > 0 && (
                            <div className="mt-8">
                                <p className="text-sm font-medium text-[var(--color-ink)]">What's included</p>
                                <ul className="mt-3 space-y-2 text-sm text-[var(--color-muted)]">
                                    {components.map((component) => (
                                        <li key={component.id} className="flex justify-between gap-4 border-b border-[var(--color-line)] pb-2">
                                            <Link href={`/products/${component.product.slug}`} className="hover:text-[var(--color-moss)]">
                                                {component.product.name}
                                            </Link>
                                            <span>× {component.quantity}</span>
                                        </li>
                                    ))}
                                </ul>
                            </div>
                        )}

                        {isDownloadable && downloadNames.length > 0 && (
                            <div className="mt-8">
                                <p className="text-sm font-medium text-[var(--color-ink)]">Instant delivery</p>
                                <ul className="mt-3 space-y-2 text-sm text-[var(--color-muted)]">
                                    {downloadNames.map((name) => (
                                        <li key={name} className="border-b border-[var(--color-line)] pb-2">{name}</li>
                                    ))}
                                </ul>
                                <p className="mt-3 text-xs text-[var(--color-muted)]">
                                    Files appear under My downloads in your account after payment.
                                </p>
                            </div>
                        )}

                        {isBooking && (
                            <div className="mt-8">
                                <p className="text-sm font-medium text-[var(--color-ink)]">Choose a date and time</p>
                                {bookingSlots.length === 0 ? (
                                    <p className="mt-3 text-sm text-[var(--color-clay)]">No slots are available right now.</p>
                                ) : (
                                    <div className="mt-3 flex flex-wrap gap-2">
                                        {bookingSlots.map((slot) => {
                                            const key = `${slot.date}|${slot.start_time}`;
                                            const selected = selectedSlot === key;
                                            return (
                                                <button
                                                    key={key}
                                                    type="button"
                                                    disabled={slot.remaining <= 0}
                                                    onClick={() => setSelectedSlot(key)}
                                                    className={`rounded-full border px-4 py-2 text-sm transition disabled:cursor-not-allowed disabled:opacity-40 ${selected ? 'border-[var(--color-moss)] bg-[var(--color-moss)] text-white' : 'border-[var(--color-line)] bg-white text-[var(--color-ink)] hover:border-[var(--color-ink)]'}`}
                                                >
                                                    {slot.date} · {slot.start_time}–{slot.end_time}
                                                    {slot.remaining > 0 ? ` · ${slot.remaining} left` : ' · Full'}
                                                </button>
                                            );
                                        })}
                                    </div>
                                )}
                            </div>
                        )}

                        {isGiftCard && (
                            <div className="mt-8 space-y-3">
                                <p className="text-sm font-medium text-[var(--color-ink)]">Gift card details</p>
                                <label className="block text-sm text-[var(--color-muted)]">
                                    Amount
                                    <input type="number" min="1" max="1000" step="1" value={giftAmount} onChange={(e) => setGiftAmount(e.target.value)} className="mt-1 w-full rounded-[2px] border border-[var(--color-line)] bg-white px-3 py-2.5 text-sm text-[var(--color-ink)]" />
                                </label>
                                <label className="block text-sm text-[var(--color-muted)]">
                                    Recipient email
                                    <input type="email" value={giftEmail} onChange={(e) => setGiftEmail(e.target.value)} className="mt-1 w-full rounded-[2px] border border-[var(--color-line)] bg-white px-3 py-2.5 text-sm text-[var(--color-ink)]" />
                                </label>
                                <label className="block text-sm text-[var(--color-muted)]">
                                    Recipient name (optional)
                                    <input type="text" value={giftName} onChange={(e) => setGiftName(e.target.value)} className="mt-1 w-full rounded-[2px] border border-[var(--color-line)] bg-white px-3 py-2.5 text-sm text-[var(--color-ink)]" />
                                </label>
                                <label className="block text-sm text-[var(--color-muted)]">
                                    Message (optional)
                                    <textarea value={giftMessage} onChange={(e) => setGiftMessage(e.target.value)} className="mt-1 w-full rounded-[2px] border border-[var(--color-line)] bg-white px-3 py-2.5 text-sm text-[var(--color-ink)]" rows={2} />
                                </label>
                                <label className="block text-sm text-[var(--color-muted)]">
                                    Delivery date (optional)
                                    <input type="date" value={giftDate} onChange={(e) => setGiftDate(e.target.value)} className="mt-1 w-full rounded-[2px] border border-[var(--color-line)] bg-white px-3 py-2.5 text-sm text-[var(--color-ink)]" />
                                </label>
                            </div>
                        )}

                        {subscriptionPlans.length > 0 && (
                            <div className="mt-8">
                                <p className="text-sm font-medium text-[var(--color-ink)]">Purchase options</p>
                                <div className="mt-3 space-y-2">
                                    <label className="flex items-center justify-between gap-4 rounded-[2px] border border-[var(--color-line)] bg-white px-4 py-3 text-sm">
                                        <span className="flex items-center gap-2">
                                            <input type="radio" name="purchase-option" checked={selectedPlanId === null} onChange={() => setSelectedPlanId(null)} />
                                            One-time purchase
                                        </span>
                                        <span>{formatMoney(displayPrice, currency, exchangeRate)}</span>
                                    </label>
                                    {subscriptionPlans.map((plan) => (
                                        <label key={plan.id} className="flex items-center justify-between gap-4 rounded-[2px] border border-[var(--color-line)] bg-white px-4 py-3 text-sm">
                                            <span className="flex items-center gap-2">
                                                <input type="radio" name="purchase-option" checked={selectedPlanId === plan.id} onChange={() => setSelectedPlanId(plan.id)} />
                                                {plan.name} · {plan.interval_label}
                                                {plan.trial_days > 0 ? ` · ${plan.trial_days}-day free trial` : ''}
                                                {plan.discount_basis_points > 0 ? ` · save ${plan.discount_basis_points / 100}%` : ''}
                                            </span>
                                            <span>{formatMoney(plan.price_cents, currency, exchangeRate)}</span>
                                        </label>
                                    ))}
                                </div>
                                {!signedIn && <p className="mt-2 text-xs text-[var(--color-muted)]">Sign in to start a subscription.</p>}
                            </div>
                        )}

                        <div className="mt-8 border-y border-[var(--color-line)] py-5">
                            <div className="flex items-center justify-between text-sm">
                                <span className="text-[var(--color-muted)]">Availability</span>
                                <span
                                    className={
                                        rawStock > 0 || allowsBackorders ? 'text-[var(--color-moss)]' : 'text-[var(--color-clay)]'
                                    }
                                >
                                    {isBooking
                                        ? 'Pick a slot above'
                                        : isGiftCard
                                          ? 'Delivered by email'
                                          : isVirtual || isDownloadable
                                            ? 'Available instantly'
                                        : isGrouped
                                          ? 'Choose quantities below'
                                          : rawStock > 0
                                            ? `In stock (${rawStock} available)`
                                            : allowsBackorders
                                              ? 'Available on backorder'
                                              : 'Out of stock'}
                                </span>
                            </div>
                        </div>

                        <div className="mt-8 flex flex-col gap-3 sm:flex-row">
                            <button
                                type="button"
                                onClick={addToCart}
                                className="inline-flex flex-1 items-center justify-center rounded-full bg-[var(--color-moss)] px-8 py-4 text-sm font-medium text-white transition hover:bg-[var(--color-moss-dark)] disabled:cursor-not-allowed disabled:opacity-50"
                                disabled={(!isGrouped && rawStock <= 0 && !allowsBackorders && !isVirtual && !isDownloadable && !isBooking && !isGiftCard) || (isConfigurable && !selectedVariant) || (isBooking && !selectedSlot) || form.processing}
                            >
                                {form.processing ? 'Adding...' : 'Add to cart'}
                            </button>
                            <Link
                                href="/cart"
                                className="inline-flex items-center justify-center rounded-full border border-[var(--color-line)] px-8 py-4 text-sm font-medium text-[var(--color-ink)] transition hover:border-[var(--color-ink)] hover:bg-white"
                            >
                                View cart
                            </Link>
                        </div>
                        <div className="mt-3 flex flex-wrap gap-3">
                            {signedIn ? (
                                <button
                                    type="button"
                                    onClick={() =>
                                        router.post('/wishlist', { product_id: product.id, variant_id: selectedVariantId }, { preserveScroll: true })
                                    }
                                    className="rounded-full border border-[var(--color-line)] px-5 py-2.5 text-sm transition hover:border-[var(--color-ink)] hover:bg-white"
                                >
                                    {inWishlist ? 'Saved to wishlist' : 'Save to wishlist'}
                                </button>
                            ) : (
                                <Link href="/login" className="rounded-full border border-[var(--color-line)] px-5 py-2.5 text-sm transition hover:border-[var(--color-ink)] hover:bg-white">
                                    Sign in to save to wishlist
                                </Link>
                            )}
                            {signedIn && (
                                <button
                                    type="button"
                                    onClick={() =>
                                        router.post('/account/quotes', {
                                            product_id: product.id,
                                            variant_id: selectedVariantId,
                                            quantity: form.data.quantity ?? 1,
                                        })
                                    }
                                    className="rounded-full border border-[var(--color-line)] px-5 py-2.5 text-sm transition hover:border-[var(--color-ink)] hover:bg-white"
                                >
                                    Request a quote
                                </button>
                            )}
                            <button
                                type="button"
                                onClick={() => router.post('/compare', { product_id: product.id }, { preserveScroll: true })}
                                className="rounded-full border border-[var(--color-line)] px-5 py-2.5 text-sm transition hover:border-[var(--color-ink)] hover:bg-white"
                            >
                                {inCompare ? 'In compare list' : 'Add to compare'}
                            </button>
                            {rating && rating.count > 0 && (
                                <span className="inline-flex items-center text-sm text-[var(--color-muted)]">
                                    <span className="mr-1 text-[#b07d2b]">{'★'.repeat(Math.round(rating.average))}</span>
                                    {rating.average.toFixed(1)} · {rating.count} review{rating.count === 1 ? '' : 's'}
                                </span>
                            )}
                        </div>

                        {attributes.length > 0 && (
                            <div className="mt-10 border-t border-[var(--color-line)] pt-6">
                                <h2 className="text-sm font-medium text-[var(--color-ink)]">Details</h2>
                                <dl className="mt-4 grid grid-cols-1 gap-3 text-sm sm:grid-cols-2">
                                    {attributes.map((attr) => (
                                        <div key={`${attr.id}-${attr.name}`} className="flex justify-between gap-4 border-b border-[var(--color-line)] pb-2">
                                            <dt className="text-[var(--color-muted)]">{attr.name}</dt>
                                            <dd className="text-[var(--color-ink)]">{attr.value}</dd>
                                        </div>
                                    ))}
                                </dl>
                            </div>
                        )}

                        <div className="mt-10 space-y-4 text-sm text-[var(--color-muted)]">
                            <div className="flex gap-3">
                                <span className="mt-0.5 h-1.5 w-1.5 rounded-full bg-[var(--color-moss)]" />
                                <p>Secure payment powered by Stripe through Rupirate Cashier.</p>
                            </div>
                            <div className="flex gap-3">
                                <span className="mt-0.5 h-1.5 w-1.5 rounded-full bg-[var(--color-moss)]" />
                                <p>Free shipping on orders over $75. Easy 30-day returns.</p>
                            </div>
                            <div className="flex gap-3">
                                <span className="mt-0.5 h-1.5 w-1.5 rounded-full bg-[var(--color-moss)]" />
                                <p>Fast, reliable storefront powered by Laravel Rust.</p>
                            </div>
                        </div>
                    </div>
                </div>
            </div>

            <section className="border-t border-[var(--color-line)]">
                <div className="mx-auto max-w-7xl px-5 py-16 sm:px-8">
                    <h2 className="font-serif text-4xl tracking-tight">Reviews</h2>
                    {rating && rating.count > 0 ? (
                        <p className="mt-3 text-sm text-[var(--color-muted)]">
                            Average <span className="text-[#b07d2b]">{'★'.repeat(Math.round(rating.average))}</span>{' '}
                            {rating.average.toFixed(1)} from {rating.count} review{rating.count === 1 ? '' : 's'}
                        </p>
                    ) : (
                        <p className="mt-3 text-sm text-[var(--color-muted)]">No reviews yet. Be the first to review this product.</p>
                    )}
                    <div className="mt-10 grid gap-10 lg:grid-cols-[1fr_380px]">
                        <ul className="space-y-6">
                            {reviews.map((review) => (
                                <li key={review.id} className="border-b border-[var(--color-line)] pb-6">
                                    <div className="flex flex-wrap items-center gap-3">
                                        <span className="text-[#b07d2b]">{'★'.repeat(review.rating)}{'☆'.repeat(5 - review.rating)}</span>
                                        <span className="font-medium">{review.title || 'Review'}</span>
                                        {review.is_verified_purchase && (
                                            <span className="rounded-full bg-[#eef7f4] px-2 py-0.5 text-[10px] font-medium tracking-wide text-[#1f5f4f] uppercase">Verified purchase</span>
                                        )}
                                    </div>
                                    <p className="mt-2 text-sm leading-6 text-[var(--color-muted)]">{review.body}</p>
                                    <div className="mt-3 flex items-center gap-4 text-xs text-[var(--color-muted)]">
                                        <span>{review.author_name}</span>
                                        <button
                                            type="button"
                                            onClick={() => router.post(`/reviews/${review.id}/helpful`, {}, { preserveScroll: true })}
                                            className="underline hover:text-[var(--color-ink)]"
                                        >
                                            Helpful ({review.helpful_count})
                                        </button>
                                    </div>
                                </li>
                            ))}
                        </ul>
                        <div className="h-fit rounded-[2px] border border-[var(--color-line)] bg-white p-6">
                            <h3 className="font-serif text-2xl tracking-tight">Write a review</h3>
                            {signedIn ? (
                                <form
                                    className="mt-4 space-y-4"
                                    onSubmit={(e) => {
                                        e.preventDefault();
                                        reviewForm.post(`/products/${product.slug}/reviews`, {
                                            preserveScroll: true,
                                            onSuccess: () => reviewForm.reset('title', 'body'),
                                        });
                                    }}
                                >
                                    <label className="block text-sm">
                                        <span className="mb-1.5 block text-[var(--color-muted)]">Rating</span>
                                        <select
                                            value={reviewForm.data.rating}
                                            onChange={(e) => reviewForm.setData('rating', Number(e.target.value))}
                                            className="w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2.5 outline-none"
                                        >
                                            {[5, 4, 3, 2, 1].map((value) => (
                                                <option key={value} value={value}>
                                                    {'★'.repeat(value)} ({value})
                                                </option>
                                            ))}
                                        </select>
                                    </label>
                                    <label className="block text-sm">
                                        <span className="mb-1.5 block text-[var(--color-muted)]">Title</span>
                                        <input value={reviewForm.data.title} onChange={(e) => reviewForm.setData('title', e.target.value)} className="w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2.5 outline-none" />
                                    </label>
                                    <label className="block text-sm">
                                        <span className="mb-1.5 block text-[var(--color-muted)]">Your review</span>
                                        <textarea required rows={4} value={reviewForm.data.body} onChange={(e) => reviewForm.setData('body', e.target.value)} className="w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2.5 outline-none" />
                                        {reviewForm.errors.body && <p className="mt-1 text-xs text-[#b45443]">{reviewForm.errors.body}</p>}
                                    </label>
                                    <button type="submit" disabled={reviewForm.processing} className="w-full rounded-[2px] bg-[var(--color-ink)] px-5 py-3 text-sm font-medium text-white disabled:opacity-60">
                                        Submit review
                                    </button>
                                    <p className="text-xs text-[var(--color-muted)]">Reviews appear after moderation.</p>
                                </form>
                            ) : (
                                <p className="mt-3 text-sm leading-6 text-[var(--color-muted)]">
                                    <Link href="/login" className="underline">Sign in</Link> to write a review.
                                </p>
                            )}
                        </div>
                    </div>
                </div>
            </section>

            {upSellProducts.length > 0 && (
                <section className="border-t border-[var(--color-line)]">
                    <div className="mx-auto max-w-7xl px-5 py-16 sm:px-8">
                        <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                            Upgrade your pick
                        </p>
                        <h2 className="mt-3 font-serif text-4xl tracking-tight">You might prefer</h2>
                        <div className="mt-10 grid gap-x-6 gap-y-12 sm:grid-cols-2 lg:grid-cols-4">
                            {upSellProducts.map((item) => (
                                <ProductCard key={item.id} product={item} />
                            ))}
                        </div>
                    </div>
                </section>
            )}

            {relatedProducts.length > 0 && (
                <section className="border-t border-[var(--color-line)] bg-[#f5f1ea]">
                    <div className="mx-auto max-w-7xl px-5 py-16 sm:px-8">
                        <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                            You may also like
                        </p>
                        <h2 className="mt-3 font-serif text-4xl tracking-tight">Related products</h2>
                        <div className="mt-10 grid gap-x-6 gap-y-12 sm:grid-cols-2 lg:grid-cols-4">
                            {relatedProducts.map((item) => (
                                <ProductCard key={item.id} product={item} />
                            ))}
                        </div>
                    </div>
                </section>
            )}
        </StoreLayout>
    );
}
