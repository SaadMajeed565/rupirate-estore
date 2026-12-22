import { Link } from '@inertiajs/react';
import { formatMoney } from '../../lib/money';
import type { Category, Product, RatingSummary } from '../../types';
import type { ProductSeller } from './productTypes';

export function ProductHeader({
    product,
    category,
    seller,
    rating,
    displayPrice,
    displayCompareAt,
    onSale,
    currency,
    exchangeRate,
    isDownloadable,
    isVirtual,
    isGiftCard,
    isBooking,
}: {
    product: Product;
    category?: Category | null;
    seller: ProductSeller | null;
    rating?: RatingSummary;
    displayPrice: number;
    displayCompareAt: number | null | undefined;
    onSale: boolean;
    currency: string;
    exchangeRate: number;
    isDownloadable: boolean;
    isVirtual: boolean;
    isGiftCard: boolean;
    isBooking: boolean;
}) {
    return (
        <>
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

            {rating && rating.count > 0 && (
                <p className="mt-3 text-sm text-[var(--color-muted)]">
                    <span className="text-warning">{'★'.repeat(Math.round(rating.average))}</span>{' '}
                    {rating.average.toFixed(1)} · {rating.count} review{rating.count === 1 ? '' : 's'}
                </p>
            )}

            <div className="mt-5 flex flex-wrap items-center gap-3">
                <p className="text-2xl text-[var(--color-ink)]">{formatMoney(displayPrice, currency, exchangeRate)}</p>
                {onSale && (
                    <p className="text-base text-[var(--color-muted)] line-through">
                        {formatMoney(displayCompareAt!, currency, exchangeRate)}
                    </p>
                )}
                {onSale && (
                    <span className="rounded-full bg-danger-soft px-3 py-1 text-xs font-medium text-[var(--color-clay)]">
                        Save {formatMoney(displayCompareAt! - displayPrice, currency, exchangeRate)}
                    </span>
                )}
            </div>

            <p className="mt-3 flex flex-wrap items-center gap-x-2 gap-y-1 text-sm text-[var(--color-muted)]">
                <span className="inline-flex items-center gap-1.5">
                    <span className="h-1.5 w-1.5 rounded-full bg-[var(--color-moss)]" />
                    {isDownloadable || isVirtual
                        ? 'Delivered instantly after payment'
                        : isGiftCard
                          ? 'Delivered by email'
                          : isBooking
                            ? 'Reserve your seat below'
                            : 'Free shipping over $75'}
                </span>
                {!isDownloadable && !isVirtual && !isGiftCard && !isBooking && <span>· 30-day returns</span>}
            </p>

            <p className="mt-7 max-w-lg text-base leading-8 text-[var(--color-muted)]">
                {product.description ||
                    'A thoughtfully made piece designed for everyday use. Quality materials, clean lines, and details that hold up over time.'}
            </p>
        </>
    );
}
