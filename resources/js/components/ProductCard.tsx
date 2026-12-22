import { Link, usePage } from '@inertiajs/react';
import { formatMoney } from '../lib/money';
import type { Product, RatingSummary, SharedProps } from '../types';
import { ProductImage } from './ProductImage';

export type CardSeller = { id: number; store_name: string; slug: string };

function stockState(product: Product): { label: string; tone: 'moss' | 'clay' | 'muted' } | null {
    switch (product.product_type) {
        case 'booking':
            return { label: 'Bookable', tone: 'moss' };
        case 'downloadable':
        case 'virtual':
            return { label: 'Instant delivery', tone: 'moss' };
        case 'gift_card':
            return { label: 'Delivered by email', tone: 'moss' };
        case 'grouped':
        case 'bundle':
            return { label: 'See options', tone: 'muted' };
        default:
            break;
    }
    if (product.stock > 0) {
        const threshold = product.low_stock_threshold ?? 5;
        return product.stock <= threshold
            ? { label: 'Low stock', tone: 'clay' }
            : { label: 'In stock', tone: 'moss' };
    }
    if (product.backorder_policy === 'allow' || product.backorder_policy === 'notify') {
        return { label: 'Available on backorder', tone: 'muted' };
    }
    return { label: 'Out of stock', tone: 'clay' };
}

const dotClass = {
    moss: 'bg-[var(--color-moss)]',
    clay: 'bg-[var(--color-clay)]',
    muted: 'bg-[var(--color-muted)]',
};

export function ProductCard({
    product,
    rating,
    seller,
}: {
    product: Product;
    rating?: RatingSummary;
    seller?: CardSeller;
}) {
    const { currency, exchangeRate } = usePage<SharedProps>().props;
    const onSale = !!product.compare_at_price_cents && product.compare_at_price_cents > product.price_cents;
    const savePercent = onSale
        ? Math.round(((product.compare_at_price_cents! - product.price_cents) / product.compare_at_price_cents!) * 100)
        : 0;
    const stock = stockState(product);

    return (
        <Link href={`/products/${product.slug}`} className="group block">
            <div className="relative overflow-hidden rounded-[2px] bg-[var(--color-sand)]">
                <div className="aspect-[4/5] overflow-hidden">
                    <ProductImage
                        src={product.image_url}
                        alt={product.name}
                        className="h-full w-full object-cover transition duration-700 group-hover:scale-[1.03]"
                    />
                </div>
                {onSale && (
                    <span className="absolute top-4 left-4 inline-flex items-center gap-1.5 bg-[var(--color-paper)]/95 px-3 py-1 text-[10px] font-medium tracking-[0.18em] text-[var(--color-clay)] uppercase">
                        <span className="h-1.5 w-1.5 rounded-full bg-[var(--color-clay)]" />
                        Sale{savePercent > 0 ? ` · save ${savePercent}%` : ''}
                    </span>
                )}
            </div>
            <div className="mt-4">
                <p className="text-[11px] tracking-[0.18em] text-[var(--color-muted)] uppercase">
                    {product.category?.name ?? 'Collection'}
                </p>
                <h3 className="mt-1.5 text-[15px] font-medium text-[var(--color-ink)] group-hover:text-[var(--color-moss)]">
                    {product.name}
                </h3>
                {rating && rating.count > 0 && (
                    <p className="mt-1 text-xs text-[var(--color-muted)]">
                        <span className="text-warning">{'★'.repeat(Math.round(rating.average))}</span>{' '}
                        {rating.average.toFixed(1)} ({rating.count} review{rating.count === 1 ? '' : 's'})
                    </p>
                )}
                {seller && (
                    <p className="mt-1 text-xs text-[var(--color-muted)]">
                        Sold by{' '}
                        <span
                            className="text-[var(--color-moss)] underline underline-offset-2"
                            onClick={(e) => {
                                e.preventDefault();
                                window.location.href = `/sellers/${seller.slug}`;
                            }}
                        >
                            {seller.store_name}
                        </span>
                    </p>
                )}
                <div className="mt-2.5 flex flex-wrap items-baseline gap-x-2.5 gap-y-1">
                    <p className="text-base font-medium text-[var(--color-ink)]">
                        {product.price_cents === 0 && (product.product_type === 'grouped' || product.product_type === 'bundle')
                            ? 'Price varies'
                            : formatMoney(product.price_cents, currency, exchangeRate)}
                    </p>
                    {onSale && (
                        <p className="text-sm text-[var(--color-muted)] line-through">
                            {formatMoney(product.compare_at_price_cents!, currency, exchangeRate)}
                        </p>
                    )}
                    {stock && (
                        <span className="ml-auto inline-flex items-center gap-1.5 text-xs text-[var(--color-muted)]">
                            <span className={`h-1.5 w-1.5 rounded-full ${dotClass[stock.tone]}`} />
                            {stock.label}
                        </span>
                    )}
                </div>
            </div>
        </Link>
    );
}
