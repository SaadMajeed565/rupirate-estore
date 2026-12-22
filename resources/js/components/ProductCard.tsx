import { Link, usePage } from '@inertiajs/react';
import { formatMoney } from '../lib/money';
import type { Product, RatingSummary, SharedProps } from '../types';

export type CardSeller = { id: number; store_name: string; slug: string };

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
    const image =
        product.image_url ||
        `https://images.unsplash.com/photo-1523275335684-37898b6baf30?auto=format&fit=crop&w=1200&q=80`;

    return (
        <Link href={`/products/${product.slug}`} className="group block">
            <div className="relative overflow-hidden rounded-[2px] bg-[#ece7df]">
                <div className="aspect-[4/5] overflow-hidden">
                    <img
                        src={image}
                        alt={product.name}
                        className="h-full w-full object-cover transition duration-700 group-hover:scale-[1.03]"
                        loading="lazy"
                    />
                </div>
                {product.compare_at_price_cents && product.compare_at_price_cents > product.price_cents && (
                    <span className="absolute left-4 top-4 bg-white/92 px-3 py-1 text-[10px] font-medium tracking-[0.18em] text-[var(--color-ink)] uppercase">
                        Sale
                    </span>
                )}
            </div>
            <div className="mt-4 flex items-start justify-between gap-4">
                <div>
                    <p className="text-[11px] tracking-[0.18em] text-[var(--color-muted)] uppercase">
                        {product.category?.name ?? 'Collection'}
                    </p>
                    <h3 className="mt-2 text-[15px] font-medium text-[var(--color-ink)]">{product.name}</h3>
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
                    {rating && rating.count > 0 && (
                        <p className="mt-1 text-xs text-[var(--color-muted)]">
                            <span className="text-[#b07d2b]">{'★'.repeat(Math.round(rating.average))}</span>{' '}
                            {rating.average.toFixed(1)} ({rating.count})
                        </p>
                    )}
                </div>
                <div className="pt-5 text-right">
                    <p className="text-sm text-[var(--color-ink)]">{formatMoney(product.price_cents, currency, exchangeRate)}</p>
                    {product.compare_at_price_cents && product.compare_at_price_cents > product.price_cents && (
                        <p className="mt-1 text-xs text-[var(--color-muted)] line-through">
                            {formatMoney(product.compare_at_price_cents, currency, exchangeRate)}
                        </p>
                    )}
                </div>
            </div>
        </Link>
    );
}
