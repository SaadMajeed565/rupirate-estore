import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { ProductCard } from '../../components/ProductCard';
import StoreLayout from '../../layouts/StoreLayout';
import type { Category, Product, SearchTerm } from '../../types';
import type { CardSeller } from '../../components/ProductCard';

type Props = {
    ratings?: Record<string, { average: number; count: number }>;
    products: Product[];
    categories: Category[];
    filters?: { category?: string; seller?: string; q?: string; sort?: string } | null;
    popularSearches?: SearchTerm[];
    sellers?: Record<string, CardSeller>;
    sellerOptions?: CardSeller[];
};

export default function ProductsIndex({ products, categories, filters, ratings = {}, popularSearches = [], sellers = {}, sellerOptions = [] }: Props) {
    const activeCategory = filters?.category ?? '';
    const [q, setQ] = useState(filters?.q ?? '');
    const sort = filters?.sort ?? '';
    const activeSeller = filters?.seller ?? '';

    function navigate(overrides: { category?: string; seller?: string; q?: string; sort?: string }) {
        const params = {
            category: overrides.category ?? activeCategory,
            seller: overrides.seller ?? activeSeller,
            q: overrides.q ?? q,
            sort: overrides.sort ?? sort,
        };
        const clean: Record<string, string> = {};
        if (params.category) clean.category = params.category;
        if (params.seller) clean.seller = params.seller;
        if (params.q) clean.q = params.q;
        if (params.sort) clean.sort = params.sort;
        router.get('/products', clean, { preserveState: true, preserveScroll: true });
    }

    function selectCategory(slug: string) {
        navigate({ category: slug });
    }
    function submitSearch(e: React.FormEvent) {
        e.preventDefault();
        navigate({ q });
    }

    return (
        <StoreLayout>
            <Head title="Shop" />

            <section className="border-b border-[var(--color-line)] bg-[#f5f1ea]">
                <div className="mx-auto max-w-7xl px-5 py-12 sm:px-8 sm:py-16">
                    <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                        The collection
                    </p>
                    <div className="mt-4 flex flex-col gap-6 md:flex-row md:items-end md:justify-between">
                        <div>
                            <h1 className="font-serif text-5xl tracking-tight sm:text-6xl">Shop</h1>
                            <p className="mt-4 max-w-xl text-base leading-8 text-[var(--color-muted)]">
                                Practical, beautiful things for everyday life. Filter by category or browse the full
                                collection.
                            </p>
                        </div>
                        <p className="text-sm text-[var(--color-muted)]">{products.length} products</p>
                    </div>
                </div>
            </section>

            <section className="mx-auto max-w-7xl px-5 py-10 sm:px-8">
                <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
                    <form onSubmit={submitSearch} className="flex w-full max-w-md gap-3">
                        <input
                            value={q}
                            onChange={(e) => setQ(e.target.value)}
                            placeholder="Search products..."
                            className="w-full rounded-full border border-[var(--color-line)] bg-white px-5 py-3 text-sm outline-none focus:border-[var(--color-moss)]"
                        />
                        <button className="rounded-full bg-[var(--color-ink)] px-5 py-3 text-sm font-medium text-white">
                            Search
                        </button>
                    </form>
                    <div className="flex items-center gap-3">
                        {sellerOptions.length > 0 && (
                            <>
                                <label className="text-sm text-[var(--color-muted)]">Sold by</label>
                                <select
                                    value={activeSeller}
                                    onChange={(e) => navigate({ seller: e.target.value })}
                                    className="rounded-full border border-[var(--color-line)] bg-white px-4 py-2.5 text-sm"
                                >
                                    <option value="">All sellers</option>
                                    {sellerOptions.map((seller) => (
                                        <option key={seller.id} value={seller.slug}>
                                            {seller.store_name}
                                        </option>
                                    ))}
                                </select>
                            </>
                        )}
                        <label className="text-sm text-[var(--color-muted)]">Sort</label>
                        <select
                            value={sort}
                            onChange={(e) => navigate({ sort: e.target.value })}
                            className="rounded-full border border-[var(--color-line)] bg-white px-4 py-2.5 text-sm"
                        >
                            <option value="">Newest</option>
                            <option value="price_asc">Price: low to high</option>
                            <option value="price_desc">Price: high to low</option>
                            <option value="name">Name</option>
                        </select>
                    </div>
                </div>
                {!filters?.q && popularSearches.length > 0 && (
                    <div className="mb-4 flex flex-wrap items-center gap-2 text-sm">
                        <span className="text-[var(--color-muted)]">Popular:</span>
                        {popularSearches.slice(0, 6).map((term) => (
                            <button
                                key={term.id}
                                type="button"
                                onClick={() => {
                                    setQ(term.term);
                                    navigate({ q: term.term });
                                }}
                                className="rounded-full border border-[var(--color-line)] px-3 py-1.5 text-xs text-[var(--color-muted)] transition hover:border-[var(--color-ink)] hover:text-[var(--color-ink)]"
                            >
                                {term.term}
                            </button>
                        ))}
                    </div>
                )}
                <div className="flex flex-wrap gap-2">
                    <button
                        type="button"
                        onClick={() => selectCategory('')}
                        className={`rounded-full px-4 py-2 text-sm transition ${
                            !activeCategory
                                ? 'bg-[var(--color-ink)] text-white'
                                : 'border border-[var(--color-line)] text-[var(--color-muted)] hover:border-[var(--color-ink)] hover:text-[var(--color-ink)]'
                        }`}
                    >
                        All
                    </button>
                    {categories.map((category) => (
                        <button
                            key={category.id}
                            type="button"
                            onClick={() => selectCategory(category.slug)}
                            className={`rounded-full px-4 py-2 text-sm transition ${
                                activeCategory === category.slug
                                    ? 'bg-[var(--color-ink)] text-white'
                                    : 'border border-[var(--color-line)] text-[var(--color-muted)] hover:border-[var(--color-ink)] hover:text-[var(--color-ink)]'
                            }`}
                        >
                            {category.name}
                        </button>
                    ))}
                </div>

                {products.length > 0 ? (
                    <div className="mt-10 grid gap-x-6 gap-y-12 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
                        {products.map((product) => (
                            <ProductCard key={product.id} product={product} rating={ratings[String(product.id)]} seller={product.seller_id ? sellers[String(product.seller_id)] : undefined} />
                        ))}
                    </div>
                ) : (
                    <div className="mt-12 rounded-[2px] border border-dashed border-[var(--color-line)] bg-white px-8 py-16 text-center">
                        <p className="font-serif text-3xl tracking-tight">
                            {filters?.q ? `No results for "${filters.q}".` : 'No products found.'}
                        </p>
                        <p className="mt-3 text-sm leading-7 text-[var(--color-muted)]">
                            {filters?.q
                                ? 'Check the spelling, try a shorter term, or browse a popular search below.'
                                : 'Try another category, or add products to your catalog.'}
                        </p>
                        {popularSearches.length > 0 && (
                            <div className="mt-6">
                                <p className="text-xs font-medium tracking-[0.2em] text-[var(--color-muted)] uppercase">
                                    Popular searches
                                </p>
                                <div className="mt-3 flex flex-wrap justify-center gap-2">
                                    {popularSearches.map((term) => (
                                        <button
                                            key={term.id}
                                            type="button"
                                            onClick={() => {
                                                setQ(term.term);
                                                navigate({ q: term.term, category: '' });
                                            }}
                                            className="rounded-full border border-[var(--color-line)] px-4 py-2 text-sm text-[var(--color-muted)] transition hover:border-[var(--color-ink)] hover:text-[var(--color-ink)]"
                                        >
                                            {term.term}
                                        </button>
                                    ))}
                                </div>
                            </div>
                        )}
                        <button
                            type="button"
                            onClick={() => selectCategory('')}
                            className="mt-6 inline-flex rounded-full bg-[var(--color-moss)] px-6 py-3 text-sm font-medium text-white"
                        >
                            Clear filter
                        </button>
                    </div>
                )}
            </section>
        </StoreLayout>
    );
}
