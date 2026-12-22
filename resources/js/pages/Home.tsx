import { Head, Link } from '@inertiajs/react';
import { ProductCard } from '../components/ProductCard';
import StoreLayout from '../layouts/StoreLayout';
import type { Banner, Category, CmsBlock, Product } from '../types';

type Props = {
    ratings?: Record<string, { average: number; count: number }>;
    sellers?: Record<string, { id: number; store_name: string; slug: string }>;
    featuredProducts: Product[];
    categories: Category[];
    newArrivals: Product[];
    banners?: Banner[];
    blocks?: CmsBlock[];
};

const fallbackImages = [
    'https://images.unsplash.com/photo-1523275335684-37898b6baf30?auto=format&fit=crop&w=1600&q=80',
    'https://images.unsplash.com/photo-1526170375885-4d8ecf77b99f?auto=format&fit=crop&w=1600&q=80',
    'https://images.unsplash.com/photo-1585386959984-a4155224a1ad?auto=format&fit=crop&w=1600&q=80',
];

export default function Home({ featuredProducts, categories, newArrivals, ratings = {}, sellers = {}, banners = [], blocks = [] }: Props) {
    const heroProduct = featuredProducts[0] ?? newArrivals[0];

    return (
        <StoreLayout>
            <Head title="Home" />

            <section className="border-b border-[var(--color-line)]">
                <div className="mx-auto grid max-w-7xl gap-10 px-5 py-10 sm:px-8 lg:grid-cols-[1.1fr_0.9fr] lg:items-end lg:py-16">
                    <div className="max-w-2xl">
                        <p className="text-xs font-medium tracking-[0.28em] text-[var(--color-moss)] uppercase">
                            The everyday collection
                        </p>
                        <h1 className="mt-6 font-serif text-5xl leading-[0.95] tracking-tight text-[var(--color-ink)] sm:text-6xl lg:text-7xl">
                            Goods made to be
                            <span className="block text-[#6a6258] italic">used and loved.</span>
                        </h1>
                        <p className="mt-8 max-w-lg text-base leading-8 text-[var(--color-muted)]">
                            A calm, considered store for quality essentials. Discover products that feel good, work
                            beautifully, and last longer than the trend.
                        </p>
                        <div className="mt-10 flex flex-wrap items-center gap-4">
                            <Link
                                href="/products"
                                className="inline-flex items-center rounded-full bg-[var(--color-moss)] px-7 py-3.5 text-sm font-medium text-white transition hover:bg-[var(--color-moss-dark)]"
                            >
                                Shop the collection
                            </Link>
                            <Link
                                href="/cart"
                                className="inline-flex items-center rounded-full border border-[var(--color-line)] px-7 py-3.5 text-sm font-medium text-[var(--color-ink)] transition hover:border-[var(--color-ink)] hover:bg-white"
                            >
                                View cart
                            </Link>
                        </div>
                        <div className="mt-12 grid grid-cols-3 gap-6 border-t border-[var(--color-line)] pt-6 text-sm">
                            <div>
                                <p className="font-medium text-[var(--color-ink)]">Rust-fast</p>
                                <p className="mt-1 text-[var(--color-muted)]">Powered by Laravel Rust.</p>
                            </div>
                            <div>
                                <p className="font-medium text-[var(--color-ink)]">Secure checkout</p>
                                <p className="mt-1 text-[var(--color-muted)]">Stripe via Rupirate.</p>
                            </div>
                            <div>
                                <p className="font-medium text-[var(--color-ink)]">Thoughtful design</p>
                                <p className="mt-1 text-[var(--color-muted)]">Built to convert.</p>
                            </div>
                        </div>
                    </div>

                    <div className="relative">
                        <div className="overflow-hidden rounded-[2px] bg-[#e8e2d9]">
                            <img
                                src={heroProduct?.image_url || fallbackImages[0]}
                                alt={heroProduct?.name || 'Featured product'}
                                className="aspect-[4/5] w-full object-cover"
                            />
                        </div>
                        <div className="absolute bottom-5 left-5 right-5 flex items-end justify-between gap-4 bg-white/88 p-5 backdrop-blur-sm">
                            <div>
                                <p className="text-[10px] tracking-[0.2em] text-[var(--color-muted)] uppercase">
                                    Featured
                                </p>
                                <p className="mt-1 font-serif text-2xl text-[var(--color-ink)]">
                                    {heroProduct?.name || 'Your next bestseller'}
                                </p>
                            </div>
                            <Link
                                href="/products"
                                className="text-sm font-medium text-[var(--color-moss)] underline underline-offset-4"
                            >
                                Explore
                            </Link>
                        </div>
                    </div>
                </div>
            </section>
            {banners.length > 0 && (
                <section className="mx-auto max-w-7xl px-5 pt-12 sm:px-8" aria-label="Promotions">
                    <div className="grid gap-5 md:grid-cols-2">
                        {banners.map((banner) => {
                            const content = (
                                <>
                                    {banner.image_url && (
                                        <img src={banner.image_url} alt="" className="h-44 w-full object-cover" />
                                    )}
                                    <div className="p-6">
                                        <p className="font-serif text-3xl tracking-tight">{banner.title}</p>
                                        {banner.subtitle && (
                                            <p className="mt-2 text-sm leading-6 text-[var(--color-muted)]">{banner.subtitle}</p>
                                        )}
                                        {banner.button_text && (
                                            <span className="mt-4 inline-flex rounded-full bg-[var(--color-moss)] px-5 py-2.5 text-sm font-medium text-white">
                                                {banner.button_text}
                                            </span>
                                        )}
                                    </div>
                                </>
                            );
                            return banner.link_url ? (
                                <Link
                                    key={banner.id}
                                    href={banner.link_url}
                                    className="overflow-hidden rounded-[2px] border border-[var(--color-line)] bg-white transition hover:border-[var(--color-moss)]"
                                >
                                    {content}
                                </Link>
                            ) : (
                                <div key={banner.id} className="overflow-hidden rounded-[2px] border border-[var(--color-line)] bg-white">
                                    {content}
                                </div>
                            );
                        })}
                    </div>
                </section>
            )}


            <section className="mx-auto max-w-7xl px-5 py-16 sm:px-8">
                <div className="flex items-end justify-between gap-6">
                    <div>
                        <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                            Shop by category
                        </p>
                        <h2 className="mt-3 font-serif text-4xl tracking-tight">Find your thing.</h2>
                    </div>
                    <Link
                        href="/products"
                        className="hidden text-sm font-medium text-[var(--color-moss)] underline underline-offset-4 sm:block"
                    >
                        View all products
                    </Link>
                </div>

                <div className="mt-10 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                    {(categories.length > 0
                        ? categories
                        : [
                              {
                                  id: 1,
                                  name: 'Home & Living',
                                  slug: 'home-living',
                                  description: 'Warm, useful pieces for every room.',
                              },
                              {
                                  id: 2,
                                  name: 'Accessories',
                                  slug: 'accessories',
                                  description: 'Small details that make a difference.',
                              },
                              {
                                  id: 3,
                                  name: 'Workspace',
                                  slug: 'workspace',
                                  description: 'Tools for focused, beautiful work.',
                              },
                          ]
                    )
                        .slice(0, 3)
                        .map((category, index) => (
                            <Link
                                key={category.id}
                                href={`/products?category=${encodeURIComponent(category.slug)}`}
                                className="group relative overflow-hidden rounded-[2px] bg-[#e7e1d8]"
                            >
                                <img
                                    src={category.image_url || fallbackImages[index % fallbackImages.length]}
                                    alt={category.name}
                                    className="aspect-[4/3] w-full object-cover transition duration-700 group-hover:scale-[1.02]"
                                    loading="lazy"
                                />
                                <div className="absolute inset-0 bg-gradient-to-t from-black/45 via-black/5 to-transparent" />
                                <div className="absolute inset-x-0 bottom-0 p-6 text-white">
                                    <p className="text-[10px] tracking-[0.2em] uppercase text-white/75">Category</p>
                                    <h3 className="mt-2 font-serif text-3xl tracking-tight">{category.name}</h3>
                                    <p className="mt-2 max-w-xs text-sm text-white/80">
                                        {category.description || 'Explore the collection.'}
                                    </p>
                                </div>
                            </Link>
                        ))}
                </div>
            </section>

            <section className="border-y border-[var(--color-line)] bg-[#f5f1ea]">
                <div className="mx-auto max-w-7xl px-5 py-16 sm:px-8">
                    <div className="flex items-end justify-between gap-6">
                        <div>
                            <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                                Featured products
                            </p>
                            <h2 className="mt-3 font-serif text-4xl tracking-tight">Picked for you.</h2>
                        </div>
                    </div>

                    {featuredProducts.length > 0 || newArrivals.length > 0 ? (
                        <div className="mt-10 grid gap-x-6 gap-y-12 sm:grid-cols-2 lg:grid-cols-4">
                            {(featuredProducts.length > 0 ? featuredProducts : newArrivals)
                                .slice(0, 4)
                                .map((product) => (
                                    <ProductCard key={product.id} product={product} rating={ratings[String(product.id)]} seller={product.seller_id ? sellers[String(product.seller_id)] : undefined} />
                                ))}
                        </div>
                    ) : (
                        <div className="mt-10 rounded-[2px] border border-dashed border-[var(--color-line)] bg-[var(--color-paper)] px-8 py-14 text-center">
                            <p className="font-serif text-3xl tracking-tight">
                                Your catalog is ready for its first products.
                            </p>
                            <p className="mx-auto mt-4 max-w-xl text-sm leading-7 text-[var(--color-muted)]">
                                Add categories and products through the database seed or admin flow, and they’ll appear
                                here automatically. The storefront, cart, and checkout foundation is already wired.
                            </p>
                            <Link
                                href="/products"
                                className="mt-8 inline-flex rounded-full bg-[var(--color-ink)] px-6 py-3 text-sm font-medium text-white"
                            >
                                Browse products
                            </Link>
                        </div>
                    )}
                </div>
            </section>

            <section className="mx-auto max-w-7xl px-5 py-16 sm:px-8">
                <div className="grid gap-10 lg:grid-cols-[0.9fr_1.1fr] lg:items-center">
                    <div className="overflow-hidden rounded-[2px] bg-[#e7e1d8]">
                        <img
                            src="https://images.unsplash.com/photo-1441986300917-64674bd600d8?auto=format&fit=crop&w=1600&q=80"
                            alt="Store interior"
                            className="aspect-[5/6] w-full object-cover"
                            loading="lazy"
                        />
                    </div>
                    <div className="max-w-xl">
                        <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                            Why this store
                        </p>
                        <h2 className="mt-4 font-serif text-4xl leading-tight tracking-tight sm:text-5xl">
                            Commerce, without the clutter.
                        </h2>
                        <div className="mt-10 space-y-8">
                            {[
                                [
                                    'Considered selection',
                                    'Every product earns its place. No noise, just the good stuff.',
                                ],
                                ['Transparent pricing', 'Clear totals, honest shipping, and no surprises at checkout.'],
                                [
                                    'Built for speed',
                                    'Laravel Rust on the backend means your store stays fast as it grows.',
                                ],
                            ].map(([title, body]) => (
                                <div key={title} className="border-t border-[var(--color-line)] pt-5">
                                    <h3 className="text-base font-medium">{title}</h3>
                                    <p className="mt-2 text-sm leading-7 text-[var(--color-muted)]">{body}</p>
                                </div>
                            ))}
                        </div>
                    </div>
                </div>
            </section>

            {blocks.length > 0 && (
                <section className="mx-auto max-w-7xl px-5 pb-16 sm:px-8" aria-label="Highlights">
                    <div className="grid gap-5 md:grid-cols-3">
                        {blocks.map((block) => (
                            <div key={block.id} className="rounded-[2px] border border-[var(--color-line)] bg-white p-6">
                                <p className="font-serif text-2xl tracking-tight">{block.title}</p>
                                <p className="mt-3 text-sm leading-7 whitespace-pre-line text-[var(--color-muted)]">{block.content}</p>
                            </div>
                        ))}
                    </div>
                </section>
            )}
        </StoreLayout>
    );
}
