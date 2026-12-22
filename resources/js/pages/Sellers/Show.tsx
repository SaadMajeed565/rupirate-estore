import { Head } from '@inertiajs/react';
import { ProductCard } from '../../components/ProductCard';
import StoreLayout from '../../layouts/StoreLayout';
import type { Product } from '../../types';

type Seller = {
    id: number;
    store_name: string;
    slug: string;
    description?: string | null;
    logo_url?: string | null;
    rating_average: number;
    rating_count: number;
};

export default function SellerShow({
    seller,
    products,
    ratings = {},
}: {
    seller: Seller;
    products: Product[];
    ratings?: Record<string, { average: number; count: number }>;
}) {
    return (
        <StoreLayout>
            <Head title={seller.store_name} />
            <section className="border-b border-[var(--color-line)] bg-[#f5f1ea]">
                <div className="mx-auto max-w-7xl px-5 py-12 sm:px-8 sm:py-16">
                    <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                        Seller storefront
                    </p>
                    <h1 className="mt-4 font-serif text-5xl tracking-tight sm:text-6xl">{seller.store_name}</h1>
                    {seller.rating_count > 0 && (
                        <p className="mt-3 text-sm text-[var(--color-muted)]">
                            <span className="text-[#b07d2b]">{'★'.repeat(Math.round(seller.rating_average))}</span>{' '}
                            {seller.rating_average.toFixed(1)} from {seller.rating_count} product review
                            {seller.rating_count === 1 ? '' : 's'}
                        </p>
                    )}
                    {seller.description && (
                        <p className="mt-4 max-w-2xl text-base leading-8 text-[var(--color-muted)]">
                            {seller.description}
                        </p>
                    )}
                </div>
            </section>
            <section className="mx-auto max-w-7xl px-5 py-10 sm:px-8">
                {products.length > 0 ? (
                    <div className="grid gap-x-6 gap-y-12 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
                        {products.map((product) => (
                            <ProductCard
                                key={product.id}
                                product={product}
                                rating={ratings[String(product.id)]}
                                seller={{ id: seller.id, store_name: seller.store_name, slug: seller.slug }}
                            />
                        ))}
                    </div>
                ) : (
                    <p className="text-sm text-[var(--color-muted)]">This seller has no live products yet.</p>
                )}
            </section>
        </StoreLayout>
    );
}
