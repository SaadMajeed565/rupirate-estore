import { Head, Link, usePage } from '@inertiajs/react';
import StoreLayout from '../../layouts/StoreLayout';
import { formatMoney } from '../../lib/money';
import type { Category, Product, SharedProps } from '../../types';

type Props = {
    ratings?: Record<string, { average: number; count: number }>; sellers?: Record<string, { id: number; store_name: string; slug: string }>; category: Category; products: Product[]; categories: Category[] };

export default function CategoryPage({ category, products, categories, ratings = {}, sellers = {} }: Props) {
    const { currency, exchangeRate } = usePage<SharedProps>().props;
    return (
        <StoreLayout>
            <Head title={category.name} />
            <section className="border-b border-[var(--color-line)] bg-[#f6f3ec]">
                <div className="mx-auto max-w-7xl px-5 py-12 sm:px-8">
                    <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                        Category
                    </p>
                    <h1 className="mt-3 font-serif text-5xl tracking-tight">{category.name}</h1>
                    {category.description && (
                        <p className="mt-4 max-w-2xl text-sm leading-7 text-[var(--color-muted)]">
                            {category.description}
                        </p>
                    )}
                    <div className="mt-6 flex flex-wrap gap-2">
                        <Link
                            href="/products"
                            className="rounded-full border border-[var(--color-line)] bg-white px-4 py-2 text-sm text-[var(--color-muted)]"
                        >
                            All
                        </Link>
                        {categories.map((c) => (
                            <Link
                                key={c.id}
                                href={`/categories/${c.slug}`}
                                className={`rounded-full border px-4 py-2 text-sm transition ${c.id === category.id ? 'border-[var(--color-moss)] bg-[var(--color-moss)] text-white' : 'border-[var(--color-line)] bg-white text-[var(--color-muted)] hover:border-[var(--color-moss)] hover:text-[var(--color-moss)]'}`}
                            >
                                {c.name}
                            </Link>
                        ))}
                    </div>
                </div>
            </section>
            <section className="mx-auto max-w-7xl px-5 py-10 sm:px-8">
                {products.length === 0 ? (
                    <div className="rounded-[2px] border border-dashed border-[var(--color-line)] bg-white px-8 py-16 text-center text-sm text-[var(--color-muted)]">
                        No products in this category yet.
                    </div>
                ) : (
                    <div className="grid gap-8 sm:grid-cols-2 xl:grid-cols-4">
                        {products.map((product) => (
                            <Link key={product.id} href={`/products/${product.slug}`} className="group">
                                <div className="relative overflow-hidden rounded-[2px] bg-[#ece7df]">
                                    <div className="aspect-[4/5]">
                                        {product.image_url ? (
                                            <img
                                                src={product.image_url}
                                                alt={product.name}
                                                className="h-full w-full object-cover transition duration-700 group-hover:scale-[1.03]"
                                            />
                                        ) : (
                                            <div className="flex h-full items-center justify-center text-[var(--color-muted)]">
                                                No image
                                            </div>
                                        )}
                                    </div>
                                </div>
                                <div className="pt-4">
                                    <h2 className="text-base font-medium tracking-tight">{product.name}</h2>
                                    {product.seller_id && sellers[String(product.seller_id)] && (
                                        <p className="mt-1 text-xs text-[var(--color-muted)]">
                                            Sold by {sellers[String(product.seller_id)].store_name}
                                        </p>
                                    )}
                                    {ratings[String(product.id)]?.count > 0 && (
                                        <p className="mt-1 text-xs text-[var(--color-muted)]">
                                            <span className="text-[#b07d2b]">{'★'.repeat(Math.round(ratings[String(product.id)].average))}</span>{' '}
                                            {ratings[String(product.id)].average.toFixed(1)} ({ratings[String(product.id)].count})
                                        </p>
                                    )}
                                    <p className="mt-2 text-sm text-[var(--color-muted)]">
                                        {formatMoney(product.price_cents, currency, exchangeRate)}
                                    </p>
                                </div>
                            </Link>
                        ))}
                    </div>
                )}
            </section>
        </StoreLayout>
    );
}
