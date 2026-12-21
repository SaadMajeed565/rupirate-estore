import { Head, Link, useForm } from '@inertiajs/react';
import { ProductCard } from '../../components/ProductCard';
import StoreLayout from '../../layouts/StoreLayout';
import { formatMoney } from '../../lib/money';
import type { Category, Product, ProductAttribute, ProductImage } from '../../types';

type Props = {
    product: Product;
    category?: Category | null;
    images?: ProductImage[];
    attributes?: ProductAttribute[];
    relatedProducts: Product[];
};

export default function ProductShow({ product, category, images = [], attributes = [], relatedProducts }: Props) {
    const form = useForm({ product_id: product.id, quantity: 1 });
    const gallery = [product.image_url, ...images.map((i) => i.url)].filter((v, i, a): v is string => Boolean(v) && a.indexOf(v) === i);
    const image = gallery[0] || 'https://images.unsplash.com/photo-1523275335684-37898b6baf30?auto=format&fit=crop&w=1600&q=80';
    const onSale = !!product.compare_at_price_cents && product.compare_at_price_cents > product.price_cents;

    function addToCart() {
        form.post('/cart');
    }

    return (
        <StoreLayout>
            <Head title={product.name} />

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

                        <div className="mt-6 flex items-center gap-3">
                            <p className="text-2xl text-[var(--color-ink)]">{formatMoney(product.price_cents)}</p>
                            {onSale && (
                                <p className="text-base text-[var(--color-muted)] line-through">
                                    {formatMoney(product.compare_at_price_cents!)}
                                </p>
                            )}
                            {onSale && (
                                <span className="rounded-full bg-[#f6e9e6] px-3 py-1 text-xs font-medium text-[var(--color-clay)]">
                                    Save {formatMoney(product.compare_at_price_cents! - product.price_cents)}
                                </span>
                            )}
                        </div>

                        <p className="mt-8 max-w-lg text-base leading-8 text-[var(--color-muted)]">
                            {product.description ||
                                'A thoughtfully made piece designed for everyday use. Quality materials, clean lines, and details that hold up over time.'}
                        </p>

                        <div className="mt-8 border-y border-[var(--color-line)] py-5">
                            <div className="flex items-center justify-between text-sm">
                                <span className="text-[var(--color-muted)]">Availability</span>
                                <span
                                    className={
                                        product.stock > 0 ? 'text-[var(--color-moss)]' : 'text-[var(--color-clay)]'
                                    }
                                >
                                    {product.stock > 0 ? `In stock (${product.stock} available)` : 'Out of stock'}
                                </span>
                            </div>
                        </div>

                        <div className="mt-8 flex flex-col gap-3 sm:flex-row">
                            <button
                                type="button"
                                onClick={addToCart}
                                className="inline-flex flex-1 items-center justify-center rounded-full bg-[var(--color-moss)] px-8 py-4 text-sm font-medium text-white transition hover:bg-[var(--color-moss-dark)] disabled:cursor-not-allowed disabled:opacity-50"
                                disabled={product.stock <= 0 || form.processing}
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
