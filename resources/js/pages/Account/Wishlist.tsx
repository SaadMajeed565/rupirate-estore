import { Link, router, usePage } from '@inertiajs/react';
import { formatMoney } from '../../lib/money';
import { ProductImage } from '../../components/ProductImage';
import type { SharedProps, WishlistEntry } from '../../types';

type Props = {
    account: { name: string; email: string; role: string };
    items: WishlistEntry[];
};

export function WishlistSection({ items }: Props) {
    const { currency, exchangeRate } = usePage<SharedProps>().props;
    return (
        <>
            {items.length === 0 ? (
                <div className="rounded-[2px] border border-dashed border-[var(--color-line)] bg-surface px-8 py-16 text-center">
                    <p className="font-serif text-3xl tracking-tight">Nothing saved yet.</p>
                    <p className="mt-3 text-sm text-[var(--color-muted)]">
                        Tap “Save to wishlist” on any product to keep it here.
                    </p>
                    <Link
                        href="/products"
                        className="mt-8 inline-flex rounded-full bg-[var(--color-moss)] px-7 py-3.5 text-sm font-medium text-white"
                    >
                        Browse products
                    </Link>
                </div>
            ) : (
                <div className="rounded-[2px] border border-[var(--color-line)] bg-surface">
                    <ul>
                        {items.map((item) => {
                            const price = item.variant?.price_cents ?? item.product.price_cents;
                            return (
                                <li
                                    key={item.id}
                                    className="flex flex-wrap items-center gap-4 border-t border-[var(--color-line)] px-6 py-4 first:border-t-0"
                                >
                                    <ProductImage
                                        src={item.product.image_url}
                                        alt={item.product.name}
                                        compact
                                        className="h-16 w-14 shrink-0 rounded-[2px] object-cover"
                                    />
                                    <div className="min-w-0 flex-1">
                                        <Link
                                            href={`/products/${item.product.slug}`}
                                            className="font-medium hover:underline"
                                        >
                                            {item.product.name}
                                        </Link>
                                        {item.variant && (
                                            <p className="mt-0.5 text-xs text-[var(--color-muted)]">
                                                {item.variant.name}
                                            </p>
                                        )}
                                        <p className="mt-1 text-sm">{formatMoney(price, currency, exchangeRate)}</p>
                                    </div>
                                    <div className="flex gap-2">
                                        <button
                                            type="button"
                                            onClick={() => router.post(`/wishlist/${item.id}/move-to-cart`)}
                                            className="rounded-[2px] bg-[var(--color-ink)] px-4 py-2 text-sm text-white"
                                        >
                                            Move to cart
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() =>
                                                router.delete(`/wishlist/${item.id}`, { preserveScroll: true })
                                            }
                                            className="rounded-[2px] border border-[var(--color-line)] px-4 py-2 text-sm"
                                        >
                                            Remove
                                        </button>
                                    </div>
                                </li>
                            );
                        })}
                    </ul>
                </div>
            )}
        </>
    );
}
