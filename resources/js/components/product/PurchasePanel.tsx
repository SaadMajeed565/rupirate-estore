import { Link, router } from '@inertiajs/react';
import { formatMoney } from '../../lib/money';
import type { Product, ProductAttribute, ProductVariant, RatingSummary } from '../../types';

export function PurchasePanel({
    rawStock,
    allowsBackorders,
    isBooking,
    isGiftCard,
    isVirtual,
    isDownloadable,
    isGrouped,
    addToCart,
    addDisabled,
    processing,
    signedIn,
    product,
    selectedVariantId,
    inWishlist,
    inCompare,
    rating,
    quantity,
    attributes,
}: {
    rawStock: number;
    allowsBackorders: boolean;
    isBooking: boolean;
    isGiftCard: boolean;
    isVirtual: boolean;
    isDownloadable: boolean;
    isGrouped: boolean;
    addToCart: () => void;
    addDisabled: boolean;
    processing: boolean;
    signedIn: boolean;
    product: Product;
    selectedVariantId: number | null;
    inWishlist: boolean;
    inCompare: boolean;
    rating?: RatingSummary;
    quantity: number;
    attributes: ProductAttribute[];
}) {
    return (
        <>
            <div className="mt-8 border-y border-[var(--color-line)] py-5">
                <div className="flex items-center justify-between text-sm">
                    <span className="text-[var(--color-muted)]">Availability</span>
                    <span className="inline-flex items-center gap-1.5 text-[var(--color-ink)]">
                        <span
                            className={`h-1.5 w-1.5 rounded-full ${
                                rawStock > 0 ||
                                allowsBackorders ||
                                isBooking ||
                                isGiftCard ||
                                isVirtual ||
                                isDownloadable
                                    ? 'bg-[var(--color-moss)]'
                                    : 'bg-[var(--color-clay)]'
                            }`}
                        />
                        {isBooking
                            ? 'Pick a slot above'
                            : isGiftCard
                              ? 'Delivered by email'
                              : isVirtual || isDownloadable
                                ? 'Available instantly'
                                : isGrouped
                                  ? 'Choose quantities below'
                                  : rawStock > 0
                                    ? rawStock <= 5
                                        ? 'Low stock — only a few left'
                                        : 'In stock'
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
                    disabled={addDisabled}
                >
                    {processing ? 'Adding...' : 'Add to cart'}
                </button>
                <Link
                    href="/cart"
                    className="inline-flex items-center justify-center rounded-full border border-[var(--color-line)] px-8 py-4 text-sm font-medium text-[var(--color-ink)] transition hover:border-[var(--color-ink)] hover:bg-surface"
                >
                    View cart
                </Link>
            </div>
            <div className="mt-3 flex flex-wrap gap-3">
                {signedIn ? (
                    <button
                        type="button"
                        onClick={() =>
                            router.post(
                                '/wishlist',
                                { product_id: product.id, variant_id: selectedVariantId },
                                { preserveScroll: true },
                            )
                        }
                        className="rounded-full border border-[var(--color-line)] px-5 py-2.5 text-sm transition hover:border-[var(--color-ink)] hover:bg-surface"
                    >
                        {inWishlist ? 'Saved to wishlist' : 'Save to wishlist'}
                    </button>
                ) : (
                    <Link
                        href="/login"
                        className="rounded-full border border-[var(--color-line)] px-5 py-2.5 text-sm transition hover:border-[var(--color-ink)] hover:bg-surface"
                    >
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
                                quantity: quantity ?? 1,
                            })
                        }
                        className="rounded-full border border-[var(--color-line)] px-5 py-2.5 text-sm transition hover:border-[var(--color-ink)] hover:bg-surface"
                    >
                        Request a quote
                    </button>
                )}
                <button
                    type="button"
                    onClick={() => router.post('/compare', { product_id: product.id }, { preserveScroll: true })}
                    className="rounded-full border border-[var(--color-line)] px-5 py-2.5 text-sm transition hover:border-[var(--color-ink)] hover:bg-surface"
                >
                    {inCompare ? 'In compare list' : 'Add to compare'}
                </button>
                {rating && rating.count > 0 && (
                    <span className="inline-flex items-center text-sm text-[var(--color-muted)]">
                        <span className="mr-1 text-warning">{'★'.repeat(Math.round(rating.average))}</span>
                        {rating.average.toFixed(1)} · {rating.count} review{rating.count === 1 ? '' : 's'}
                    </span>
                )}
            </div>

            {attributes.length > 0 && (
                <div className="mt-10 border-t border-[var(--color-line)] pt-6">
                    <h2 className="text-sm font-medium text-[var(--color-ink)]">Details</h2>
                    <dl className="mt-4 grid grid-cols-1 gap-3 text-sm sm:grid-cols-2">
                        {attributes.map((attr) => (
                            <div
                                key={`${attr.id}-${attr.name}`}
                                className="flex justify-between gap-4 border-b border-[var(--color-line)] pb-2"
                            >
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
                    <p>Secure checkout — card, bank transfer, or cash on delivery.</p>
                </div>
                <div className="flex gap-3">
                    <span className="mt-0.5 h-1.5 w-1.5 rounded-full bg-[var(--color-moss)]" />
                    <p>Free shipping on orders over $75. Easy 30-day returns.</p>
                </div>
                <div className="flex gap-3">
                    <span className="mt-0.5 h-1.5 w-1.5 rounded-full bg-[var(--color-moss)]" />
                    <p>Questions about this product? Message us from the contact page.</p>
                </div>
            </div>
        </>
    );
}

export function MobilePurchaseBar({
    selectedVariant,
    product,
    displayPrice,
    displayCompareAt,
    onSale,
    currency,
    exchangeRate,
    addToCart,
    addDisabled,
    processing,
    isBooking,
    selectedSlot,
    cookieConsent,
}: {
    selectedVariant: ProductVariant | null;
    product: Product;
    displayPrice: number;
    displayCompareAt: number | null | undefined;
    onSale: boolean;
    currency: string;
    exchangeRate: number;
    addToCart: () => void;
    addDisabled: boolean;
    processing: boolean;
    isBooking: boolean;
    selectedSlot: string;
    cookieConsent: { set: boolean; analytics: boolean; marketing: boolean } | undefined;
}) {
    return (
        <div
            className={`fixed inset-x-0 z-30 border-t border-[var(--color-line)] bg-[var(--color-paper)]/97 px-5 py-3 backdrop-blur lg:hidden ${cookieConsent?.set ? 'bottom-0' : 'bottom-[104px] sm:bottom-[64px]'}`}
        >
            <div className="flex items-center gap-4">
                <div className="min-w-0">
                    <p className="truncate text-[11px] tracking-[0.18em] text-[var(--color-muted)] uppercase">
                        {selectedVariant?.name ?? product.name}
                    </p>
                    <p className="truncate text-base font-medium">
                        {formatMoney(displayPrice, currency, exchangeRate)}
                        {onSale && (
                            <span className="ml-2 text-sm font-normal text-[var(--color-muted)] line-through">
                                {formatMoney(displayCompareAt!, currency, exchangeRate)}
                            </span>
                        )}
                    </p>
                </div>
                <button
                    type="button"
                    onClick={addToCart}
                    disabled={addDisabled}
                    className="ml-auto shrink-0 rounded-full bg-[var(--color-moss)] px-6 py-3 text-sm font-medium text-white transition hover:bg-[var(--color-moss-dark)] disabled:cursor-not-allowed disabled:opacity-50"
                >
                    {processing ? 'Adding...' : isBooking && !selectedSlot ? 'Pick a slot' : 'Add to cart'}
                </button>
            </div>
        </div>
    );
}
