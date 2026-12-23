import { Head, Link, usePage } from '@inertiajs/react';
import { ProductCard } from '../components/ProductCard';
import { ProductImage } from '../components/ProductImage';
import StoreLayout from '../layouts/StoreLayout';
import { formatMoney } from '../lib/money';
import type { Banner, Category, CmsBlock, Product, SharedProps } from '../types';

type Props = {
    ratings?: Record<string, { average: number; count: number }>;
    sellers?: Record<string, { id: number; store_name: string; slug: string }>;
    featuredProducts: Product[];
    categories: Category[];
    categoryCounts?: Record<string, number>;
    newArrivals: Product[];
    banners?: Banner[];
    blocks?: CmsBlock[];
};

export default function Home({
    featuredProducts,
    categories,
    categoryCounts = {},
    newArrivals,
    ratings = {},
    sellers = {},
    banners = [],
    blocks = [],
}: Props) {
    const { currency, exchangeRate } = usePage<SharedProps>().props;
    const heroProduct =
        featuredProducts.find((p) => p.product_type !== 'gift_card') ??
        newArrivals.find((p) => p.product_type !== 'gift_card') ??
        featuredProducts[0] ??
        newArrivals[0];
    const heroRating = heroProduct ? ratings[String(heroProduct.id)] : undefined;
    // The first scheduled CMS banner drives the hero copy when one is live;
    // otherwise the featured product sells itself. Remaining banners keep
    // their promo row below.
    const heroBanner = banners[0];
    const promoBanners = banners.slice(1);
    const heroCategory = heroProduct?.category ?? categories[0];
    const heroOnSale =
        !!heroProduct?.compare_at_price_cents && heroProduct.compare_at_price_cents > heroProduct.price_cents;

    return (
        <StoreLayout>
            <Head title="Home" />

            <section className="border-b border-[var(--color-line)]">
                <div className="mx-auto grid max-w-7xl gap-10 px-5 py-10 sm:px-8 lg:grid-cols-[1.1fr_0.9fr] lg:items-center lg:py-14">
                    <div className="max-w-2xl">
                        <p className="text-xs font-medium tracking-[0.28em] text-[var(--color-moss)] uppercase">
                            {heroBanner
                                ? 'Limited offer'
                                : heroCategory
                                  ? `Featured in ${heroCategory.name}`
                                  : 'The everyday collection'}
                        </p>
                        <h1 className="mt-5 font-serif text-5xl leading-[0.98] tracking-tight text-[var(--color-ink)] sm:text-6xl">
                            {heroBanner?.title ?? heroProduct?.name ?? 'Goods made to be used and loved.'}
                        </h1>
                        <p className="mt-6 max-w-lg text-base leading-8 text-[var(--color-muted)]">
                            {heroBanner?.subtitle ??
                                heroProduct?.description ??
                                'A calm, considered store for quality essentials. Discover products that feel good, work beautifully, and last longer than the trend.'}
                        </p>
                        {heroProduct && !heroBanner && (
                            <div className="mt-6 flex flex-wrap items-baseline gap-x-3 gap-y-1">
                                <p className="text-2xl font-medium text-[var(--color-ink)]">
                                    {formatMoney(heroProduct.price_cents, currency, exchangeRate)}
                                </p>
                                {heroOnSale && (
                                    <>
                                        <p className="text-base text-[var(--color-muted)] line-through">
                                            {formatMoney(heroProduct.compare_at_price_cents!, currency, exchangeRate)}
                                        </p>
                                        <span className="inline-flex items-center gap-1.5 rounded-full bg-danger-soft px-3 py-1 text-xs font-medium text-[var(--color-clay)]">
                                            <span className="h-1.5 w-1.5 rounded-full bg-[var(--color-clay)]" />
                                            Sale — save{' '}
                                            {formatMoney(
                                                heroProduct.compare_at_price_cents! - heroProduct.price_cents,
                                                currency,
                                                exchangeRate,
                                            )}
                                        </span>
                                    </>
                                )}
                                {heroRating && heroRating.count > 0 && (
                                    <p className="text-sm text-[var(--color-muted)]">
                                        <span className="text-warning">
                                            {'★'.repeat(Math.round(heroRating.average))}
                                        </span>{' '}
                                        {heroRating.average.toFixed(1)} ({heroRating.count} review
                                        {heroRating.count === 1 ? '' : 's'})
                                    </p>
                                )}
                            </div>
                        )}
                        <div className="mt-9 flex flex-wrap items-center gap-4">
                            <Link
                                href={
                                    heroBanner?.link_url ??
                                    (heroProduct ? `/products/${heroProduct.slug}` : '/products')
                                }
                                className="inline-flex items-center rounded-full bg-[var(--color-moss)] px-7 py-3.5 text-sm font-medium text-white transition hover:bg-[var(--color-moss-dark)]"
                            >
                                {heroBanner?.button_text ??
                                    (heroProduct ? `Shop ${heroProduct.name}` : 'Shop the collection')}
                            </Link>
                            {heroCategory && (
                                <Link
                                    href={`/categories/${encodeURIComponent(heroCategory.slug)}`}
                                    className="inline-flex items-center rounded-full border border-[var(--color-line)] px-7 py-3.5 text-sm font-medium text-[var(--color-ink)] transition hover:border-[var(--color-ink)] hover:bg-surface"
                                >
                                    Browse {heroCategory.name}
                                </Link>
                            )}
                        </div>
                        <div className="mt-11 grid grid-cols-3 gap-6 border-t border-[var(--color-line)] pt-6 text-sm">
                            <div>
                                <p className="font-medium text-[var(--color-ink)]">Free shipping</p>
                                <p className="mt-1 text-[var(--color-muted)]">On orders over $75.</p>
                            </div>
                            <div>
                                <p className="font-medium text-[var(--color-ink)]">Easy returns</p>
                                <p className="mt-1 text-[var(--color-muted)]">30 days, no fuss.</p>
                            </div>
                            <div>
                                <p className="font-medium text-[var(--color-ink)]">Secure checkout</p>
                                <p className="mt-1 text-[var(--color-muted)]">
                                    Cards, bank transfer, or cash on delivery.
                                </p>
                            </div>
                        </div>
                    </div>

                    <div className="relative">
                        <div className="overflow-hidden rounded-[2px] bg-[var(--color-sand)]">
                            <ProductImage
                                src={heroBanner?.image_url ?? heroProduct?.image_url}
                                alt={heroProduct?.name ?? heroBanner?.title ?? 'Featured product'}
                                className="aspect-[4/5] w-full object-cover sm:aspect-[5/4] lg:aspect-[4/5]"
                                eager
                            />
                        </div>
                        {heroProduct && (
                            <div className="absolute right-5 bottom-5 left-5 flex items-end justify-between gap-4 bg-surface/92 p-5 backdrop-blur-sm">
                                <div>
                                    <p className="text-[10px] tracking-[0.2em] text-[var(--color-muted)] uppercase">
                                        Featured
                                    </p>
                                    <p className="mt-1 font-serif text-2xl text-[var(--color-ink)]">
                                        {heroProduct.name}
                                    </p>
                                    <p className="mt-0.5 text-sm text-[var(--color-muted)]">
                                        {formatMoney(heroProduct.price_cents, currency, exchangeRate)}
                                        {heroOnSale &&
                                            ` · was ${formatMoney(heroProduct.compare_at_price_cents!, currency, exchangeRate)}`}
                                    </p>
                                </div>
                                <Link
                                    href={`/products/${heroProduct.slug}`}
                                    className="shrink-0 text-sm font-medium text-[var(--color-moss)] underline underline-offset-4"
                                >
                                    View product
                                </Link>
                            </div>
                        )}
                    </div>
                </div>
            </section>

            {promoBanners.length > 0 && (
                <section className="mx-auto max-w-7xl px-5 pt-12 sm:px-8" aria-label="Promotions">
                    <div className="grid gap-5 md:grid-cols-2">
                        {promoBanners.map((banner) => {
                            const content = (
                                <>
                                    {banner.image_url && (
                                        <ProductImage
                                            src={banner.image_url}
                                            alt=""
                                            className="h-44 w-full object-cover"
                                        />
                                    )}
                                    <div className="p-6">
                                        <p className="font-serif text-3xl tracking-tight">{banner.title}</p>
                                        {banner.subtitle && (
                                            <p className="mt-2 text-sm leading-6 text-[var(--color-muted)]">
                                                {banner.subtitle}
                                            </p>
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
                                    className="overflow-hidden rounded-[2px] border border-[var(--color-line)] bg-surface transition hover:border-[var(--color-moss)]"
                                >
                                    {content}
                                </Link>
                            ) : (
                                <div
                                    key={banner.id}
                                    className="overflow-hidden rounded-[2px] border border-[var(--color-line)] bg-surface"
                                >
                                    {content}
                                </div>
                            );
                        })}
                    </div>
                </section>
            )}

            {categories.length > 0 && (
                <section className="mx-auto max-w-7xl px-5 py-14 sm:px-8">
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

                    <div className="mt-9 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        {categories.slice(0, 6).map((category) => {
                            const count = categoryCounts[String(category.id)];
                            return (
                                <Link
                                    key={category.id}
                                    href={`/categories/${encodeURIComponent(category.slug)}`}
                                    className="group relative overflow-hidden rounded-[2px] bg-[var(--color-sand)]"
                                >
                                    <ProductImage
                                        src={category.image_url}
                                        alt={category.name}
                                        className="aspect-[4/3] w-full object-cover transition duration-700 group-hover:scale-[1.02]"
                                    />
                                    <div className="absolute inset-0 bg-gradient-to-t from-black/55 via-black/10 to-transparent" />
                                    <div className="absolute inset-x-0 bottom-0 p-6 text-white">
                                        <p className="text-[10px] tracking-[0.2em] text-white/75 uppercase">
                                            {count !== undefined
                                                ? `${count} product${count === 1 ? '' : 's'}`
                                                : 'Category'}
                                        </p>
                                        <h3 className="mt-1.5 font-serif text-3xl tracking-tight">{category.name}</h3>
                                        {category.description && (
                                            <p className="mt-1.5 line-clamp-2 max-w-xs text-sm text-white/85">
                                                {category.description}
                                            </p>
                                        )}
                                        <p className="mt-3 text-sm font-medium underline underline-offset-4">
                                            Shop {category.name}
                                        </p>
                                    </div>
                                </Link>
                            );
                        })}
                    </div>
                </section>
            )}

            <section className="border-y border-[var(--color-line)] bg-sand">
                <div className="mx-auto max-w-7xl px-5 py-14 sm:px-8">
                    <div className="flex items-end justify-between gap-6">
                        <div>
                            <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                                Featured products
                            </p>
                            <h2 className="mt-3 font-serif text-4xl tracking-tight">Picked for you.</h2>
                        </div>
                        <Link
                            href="/products"
                            className="hidden text-sm font-medium text-[var(--color-moss)] underline underline-offset-4 sm:block"
                        >
                            Shop all
                        </Link>
                    </div>

                    {featuredProducts.length > 0 || newArrivals.length > 0 ? (
                        <div className="mt-9 grid gap-x-6 gap-y-12 sm:grid-cols-2 lg:grid-cols-4">
                            {(featuredProducts.length > 0 ? featuredProducts : newArrivals)
                                .slice(0, 4)
                                .map((product) => (
                                    <ProductCard
                                        key={product.id}
                                        product={product}
                                        rating={ratings[String(product.id)]}
                                        seller={product.seller_id ? sellers[String(product.seller_id)] : undefined}
                                    />
                                ))}
                        </div>
                    ) : (
                        <div className="mt-9 rounded-[2px] border border-dashed border-[var(--color-line)] bg-[var(--color-paper)] px-8 py-14 text-center">
                            <p className="font-serif text-3xl tracking-tight">New products are on their way.</p>
                            <p className="mx-auto mt-4 max-w-xl text-sm leading-7 text-[var(--color-muted)]">
                                Our shelves are being stocked. Check back soon, or browse the shop for what has just
                                landed.
                            </p>
                            <Link
                                href="/products"
                                className="mt-8 inline-flex rounded-full bg-[var(--color-ink)] px-6 py-3 text-sm font-medium text-white"
                            >
                                Browse products
                            </Link>
                        </div>
                    )}

                    {newArrivals.length > 0 && featuredProducts.length > 0 && (
                        <>
                            <div className="mt-16 flex items-end justify-between gap-6">
                                <div>
                                    <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                                        Just landed
                                    </p>
                                    <h2 className="mt-3 font-serif text-4xl tracking-tight">New arrivals.</h2>
                                </div>
                            </div>
                            <div className="mt-9 grid gap-x-6 gap-y-12 sm:grid-cols-2 lg:grid-cols-4">
                                {newArrivals.slice(0, 4).map((product) => (
                                    <ProductCard
                                        key={product.id}
                                        product={product}
                                        rating={ratings[String(product.id)]}
                                        seller={product.seller_id ? sellers[String(product.seller_id)] : undefined}
                                    />
                                ))}
                            </div>
                        </>
                    )}
                </div>
            </section>

            <section className="mx-auto max-w-7xl px-5 py-14 sm:px-8">
                <div className="grid gap-10 lg:grid-cols-[0.9fr_1.1fr] lg:items-center">
                    <div className="overflow-hidden rounded-[2px] bg-[var(--color-sand)]">
                        <ProductImage
                            src={categories[1]?.image_url ?? categories[0]?.image_url}
                            alt={categories[1]?.name ?? categories[0]?.name ?? 'Our store'}
                            className="aspect-[5/4] w-full object-cover lg:aspect-[5/6]"
                        />
                    </div>
                    <div className="max-w-xl">
                        <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                            Why shop with us
                        </p>
                        <h2 className="mt-4 font-serif text-4xl leading-tight tracking-tight sm:text-5xl">
                            Commerce, without the clutter.
                        </h2>
                        <div className="mt-10 space-y-8">
                            {[
                                [
                                    'Considered selection',
                                    'Every product earns its place. No noise, just the good stuff — from our own shelves and independent sellers.',
                                ],
                                [
                                    'Transparent pricing',
                                    'Clear totals, honest shipping, and every discount named before you pay.',
                                ],
                                [
                                    'Help when you need it',
                                    'Order tracking, easy returns, and a real person on the other end of the contact page.',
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
                <section className="mx-auto max-w-7xl px-5 pb-14 sm:px-8" aria-label="Highlights">
                    <div className="grid gap-5 md:grid-cols-3">
                        {blocks.map((block) => (
                            <div
                                key={block.id}
                                className="rounded-[2px] border border-[var(--color-line)] bg-surface p-6"
                            >
                                <p className="font-serif text-2xl tracking-tight">{block.title}</p>
                                <p className="mt-3 text-sm leading-7 whitespace-pre-line text-[var(--color-muted)]">
                                    {block.content}
                                </p>
                            </div>
                        ))}
                    </div>
                </section>
            )}
        </StoreLayout>
    );
}
