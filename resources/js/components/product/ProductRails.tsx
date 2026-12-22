import { ProductCard } from '../ProductCard';
import type { Product } from '../../types';

export function UpSellRail({ products }: { products: Product[] }) {
    return (
        <section className="border-t border-[var(--color-line)]">
            <div className="mx-auto max-w-7xl px-5 py-16 sm:px-8">
                <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                    Upgrade your pick
                </p>
                <h2 className="mt-3 font-serif text-4xl tracking-tight">You might prefer</h2>
                <div className="mt-10 grid gap-x-6 gap-y-12 sm:grid-cols-2 lg:grid-cols-4">
                    {products.map((item) => (
                        <ProductCard key={item.id} product={item} />
                    ))}
                </div>
            </div>
        </section>
    );
}

export function RelatedRail({ products }: { products: Product[] }) {
    return (
        <section className="border-t border-[var(--color-line)] bg-sand">
            <div className="mx-auto max-w-7xl px-5 py-16 sm:px-8">
                <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                    You may also like
                </p>
                <h2 className="mt-3 font-serif text-4xl tracking-tight">Related products</h2>
                <div className="mt-10 grid gap-x-6 gap-y-12 sm:grid-cols-2 lg:grid-cols-4">
                    {products.map((item) => (
                        <ProductCard key={item.id} product={item} />
                    ))}
                </div>
            </div>
        </section>
    );
}
