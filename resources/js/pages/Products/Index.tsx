import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { ProductCard } from '../../components/ProductCard';
import type { CardSeller } from '../../components/ProductCard';
import StoreLayout from '../../layouts/StoreLayout';
import type { Category, Product, SearchTerm } from '../../types';

type Filters = {
    category?: string;
    seller?: string;
    q?: string;
    sort?: string;
    page?: number;
    totalPages?: number;
    total?: number;
};

type Props = {
    ratings?: Record<string, { average: number; count: number }>;
    products: Product[];
    categories: Category[];
    /** Set on the `/categories/{slug}` landing, which renders this Shop page. */
    category?: Category | null;
    filters?: Filters | null;
    popularSearches?: SearchTerm[];
    sellers?: Record<string, CardSeller>;
    sellerOptions?: CardSeller[];
};

const SORT_LABELS: Record<string, string> = {
    '': 'Newest first',
    price_asc: 'Price: low to high',
    price_desc: 'Price: high to low',
    name: 'Name A–Z',
};

export default function ProductsIndex({
    products,
    categories,
    category = null,
    filters,
    ratings = {},
    popularSearches = [],
    sellers = {},
    sellerOptions = [],
}: Props) {
    const activeCategory = filters?.category ?? '';
    const activeSeller = filters?.seller ?? '';
    const sort = filters?.sort ?? '';
    const page = filters?.page ?? 1;
    const totalPages = filters?.totalPages ?? 1;
    const total = filters?.total ?? products.length;
    const [q, setQ] = useState(filters?.q ?? '');
    const [drawerOpen, setDrawerOpen] = useState(false);

    const activeCategoryObject =
        category?.slug === activeCategory ? category : categories.find((c) => c.slug === activeCategory);
    const activeCategoryName = activeCategoryObject?.name;
    const activeSellerName = sellerOptions.find((s) => s.slug === activeSeller)?.store_name;
    const activeFilterCount =
        (activeCategory ? 1 : 0) + (activeSeller ? 1 : 0) + (filters?.q ? 1 : 0) + (sort ? 1 : 0);

    function navigate(overrides: Partial<Filters>) {
        const params = {
            category: overrides.category ?? activeCategory,
            seller: overrides.seller ?? activeSeller,
            q: overrides.q ?? filters?.q ?? '',
            sort: overrides.sort ?? sort,
            page: overrides.page ?? 1,
        };
        const clean: Record<string, string> = {};
        if (params.seller) clean.seller = params.seller;
        if (params.q) clean.q = params.q;
        if (params.sort) clean.sort = params.sort;
        if (params.page > 1) clean.page = String(params.page);
        // A selected category lives at its canonical landing URL; the
        // unfiltered shop stays at /products. Other filters ride along.
        const target = params.category ? `/categories/${encodeURIComponent(params.category)}` : '/products';
        router.get(target, clean, { preserveState: true, preserveScroll: true });
    }

    function clearAll() {
        setQ('');
        setDrawerOpen(false);
        router.get('/products', {}, { preserveState: true, preserveScroll: true });
    }

    function submitSearch(e: React.FormEvent) {
        e.preventDefault();
        navigate({ q });
    }

    const chips: { key: string; label: string; clear: () => void }[] = [];
    if (filters?.q) {
        chips.push({
            key: 'q',
            label: `Search: “${filters.q}”`,
            clear: () => {
                setQ('');
                navigate({ q: '' });
            },
        });
    }
    if (activeCategory) {
        chips.push({
            key: 'category',
            label: activeCategoryName ?? activeCategory,
            clear: () => navigate({ category: '' }),
        });
    }
    if (activeSeller) {
        chips.push({
            key: 'seller',
            label: `Sold by ${activeSellerName ?? activeSeller}`,
            clear: () => navigate({ seller: '' }),
        });
    }
    if (sort) {
        chips.push({ key: 'sort', label: SORT_LABELS[sort] ?? sort, clear: () => navigate({ sort: '' }) });
    }

    const renderFilterControls = (prefix: string) => (
        <div className="space-y-7">
            <div>
                <p className="text-xs font-medium tracking-[0.2em] text-[var(--color-muted)] uppercase">Category</p>
                <ul className="mt-3 space-y-1">
                    <li>
                        <button
                            type="button"
                            onClick={() => navigate({ category: '' })}
                            aria-pressed={!activeCategory}
                            className={`flex w-full items-center justify-between rounded-[2px] px-3 py-2 text-left text-sm transition ${
                                !activeCategory
                                    ? 'bg-[var(--color-ink)] font-medium text-white'
                                    : 'text-[var(--color-muted)] hover:bg-surface hover:text-[var(--color-ink)]'
                            }`}
                        >
                            All products
                        </button>
                    </li>
                    {categories.map((category) => (
                        <li key={category.id}>
                            <button
                                type="button"
                                onClick={() => navigate({ category: category.slug })}
                                aria-pressed={activeCategory === category.slug}
                                className={`flex w-full items-center justify-between rounded-[2px] px-3 py-2 text-left text-sm transition ${
                                    activeCategory === category.slug
                                        ? 'bg-[var(--color-ink)] font-medium text-white'
                                        : 'text-[var(--color-muted)] hover:bg-surface hover:text-[var(--color-ink)]'
                                }`}
                            >
                                {category.name}
                            </button>
                        </li>
                    ))}
                </ul>
            </div>

            {sellerOptions.length > 0 && (
                <div>
                    <label
                        htmlFor={`${prefix}-seller`}
                        className="text-xs font-medium tracking-[0.2em] text-[var(--color-muted)] uppercase"
                    >
                        Sold by
                    </label>
                    <select
                        id={`${prefix}-seller`}
                        value={activeSeller}
                        onChange={(e) => navigate({ seller: e.target.value })}
                        className="mt-3 w-full rounded-[2px] border border-[var(--color-line)] bg-surface px-3 py-2.5 text-sm"
                    >
                        <option value="">All sellers</option>
                        {sellerOptions.map((seller) => (
                            <option key={seller.id} value={seller.slug}>
                                {seller.store_name}
                            </option>
                        ))}
                    </select>
                </div>
            )}

            <div>
                <label
                    htmlFor={`${prefix}-sort`}
                    className="text-xs font-medium tracking-[0.2em] text-[var(--color-muted)] uppercase"
                >
                    Sort by
                </label>
                <select
                    id={`${prefix}-sort`}
                    value={sort}
                    onChange={(e) => navigate({ sort: e.target.value })}
                    className="mt-3 w-full rounded-[2px] border border-[var(--color-line)] bg-surface px-3 py-2.5 text-sm"
                >
                    {Object.entries(SORT_LABELS).map(([value, label]) => (
                        <option key={value || 'newest'} value={value}>
                            {label}
                        </option>
                    ))}
                </select>
            </div>

            {activeFilterCount > 0 && (
                <button
                    type="button"
                    onClick={clearAll}
                    className="text-sm font-medium text-[var(--color-clay)] underline underline-offset-4"
                >
                    Clear all filters
                </button>
            )}
        </div>
    );

    return (
        <StoreLayout>
            <Head title={activeCategoryName ?? 'Shop'} />

            <section className="border-b border-[var(--color-line)] bg-sand">
                <div className="mx-auto max-w-7xl px-5 py-8 sm:px-8">
                    <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                        {activeCategoryName ? 'Category' : 'The collection'}
                    </p>
                    <div className="mt-2 flex flex-wrap items-end justify-between gap-3">
                        <h1 className="font-serif text-4xl tracking-tight sm:text-5xl">
                            {filters?.q
                                ? `Results for “${filters.q}”`
                                : (activeCategoryName ?? 'Shop')}
                        </h1>
                        <p className="text-sm text-[var(--color-muted)]" aria-live="polite">
                            {total} product{total === 1 ? '' : 's'}
                            {filters?.q || activeSeller || sort ? ' matching your filters' : ''}
                        </p>
                    </div>
                    {activeCategoryObject?.description && (
                        <p className="mt-3 max-w-2xl text-sm leading-7 text-[var(--color-muted)]">
                            {activeCategoryObject.description}
                        </p>
                    )}
                </div>
            </section>

            <section className="mx-auto max-w-7xl px-5 py-8 sm:px-8">
                <div className="lg:grid lg:grid-cols-[220px_1fr] lg:gap-10">
                    <aside className="hidden lg:block" aria-label="Filters">
                        <div className="sticky top-28">{renderFilterControls('rail')}</div>
                    </aside>

                    <div>
                        <div className="flex flex-wrap items-center gap-3">
                            <form onSubmit={submitSearch} className="flex min-w-0 flex-1 gap-2 sm:max-w-md">
                                <label htmlFor="shop-search" className="sr-only">
                                    Search products
                                </label>
                                <input
                                    id="shop-search"
                                    value={q}
                                    onChange={(e) => setQ(e.target.value)}
                                    placeholder="Search products..."
                                    className="w-full min-w-0 rounded-full border border-[var(--color-line)] bg-surface px-5 py-2.5 text-sm focus:border-[var(--color-moss)]"
                                />
                                <button className="shrink-0 rounded-full bg-[var(--color-ink)] px-5 py-2.5 text-sm font-medium text-white">
                                    Search
                                </button>
                            </form>
                            <button
                                type="button"
                                onClick={() => setDrawerOpen(true)}
                                aria-expanded={drawerOpen}
                                className="inline-flex shrink-0 items-center gap-2 rounded-full border border-[var(--color-line)] bg-surface px-5 py-2.5 text-sm font-medium lg:hidden"
                            >
                                Filters
                                {activeFilterCount > 0 && (
                                    <span className="inline-flex h-5 min-w-5 items-center justify-center rounded-full bg-[var(--color-moss)] px-1 text-[11px] font-medium text-white">
                                        {activeFilterCount}
                                    </span>
                                )}
                            </button>
                            <div className="ml-auto hidden items-center gap-2 sm:flex lg:hidden">
                                <label htmlFor="shop-sort" className="text-sm text-[var(--color-muted)]">
                                    Sort
                                </label>
                                <select
                                    id="shop-sort"
                                    value={sort}
                                    onChange={(e) => navigate({ sort: e.target.value })}
                                    className="rounded-full border border-[var(--color-line)] bg-surface px-4 py-2.5 text-sm"
                                >
                                    {Object.entries(SORT_LABELS).map(([value, label]) => (
                                        <option key={value || 'newest'} value={value}>
                                            {label}
                                        </option>
                                    ))}
                                </select>
                            </div>
                        </div>

                        {chips.length > 0 && (
                            <div className="mt-4 flex flex-wrap items-center gap-2" aria-label="Active filters">
                                {chips.map((chip) => (
                                    <button
                                        key={chip.key}
                                        type="button"
                                        onClick={chip.clear}
                                        aria-label={`Remove filter ${chip.label}`}
                                        className="inline-flex items-center gap-1.5 rounded-full bg-[var(--color-ink)] py-1.5 pr-3 pl-4 text-xs font-medium text-white transition hover:bg-[var(--color-moss-dark)]"
                                    >
                                        {chip.label}
                                        <span aria-hidden="true">×</span>
                                    </button>
                                ))}
                                <button
                                    type="button"
                                    onClick={clearAll}
                                    className="text-xs font-medium text-[var(--color-clay)] underline underline-offset-4"
                                >
                                    Clear all
                                </button>
                            </div>
                        )}

                        {!filters?.q && popularSearches.length > 0 && (
                            <div className="mt-4 flex flex-wrap items-center gap-2 text-sm">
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

                        {products.length > 0 ? (
                            <div className="mt-8 grid gap-x-6 gap-y-12 sm:grid-cols-2 xl:grid-cols-3">
                                {products.map((product) => (
                                    <ProductCard
                                        key={product.id}
                                        product={product}
                                        rating={ratings[String(product.id)]}
                                        seller={product.seller_id ? sellers[String(product.seller_id)] : undefined}
                                    />
                                ))}
                            </div>
                        ) : (
                            <div className="mt-10 rounded-[2px] border border-dashed border-[var(--color-line)] bg-surface px-8 py-16 text-center">
                                <p className="font-serif text-3xl tracking-tight">
                                    {filters?.q
                                        ? `No results for "${filters.q}".`
                                        : activeCategoryName && total === 0 && !activeSeller && !sort
                                          ? `No products in ${activeCategoryName} yet.`
                                          : 'No products match these filters.'}
                                </p>
                                <p className="mt-3 text-sm leading-7 text-[var(--color-muted)]">
                                    {filters?.q
                                        ? 'Check the spelling, try a shorter term, or clear the filters to browse everything.'
                                        : 'Try a different category or seller, or clear the filters to see the full collection.'}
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
                                                        navigate({ q: term.term, category: '', seller: '' });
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
                                    onClick={clearAll}
                                    className="mt-6 inline-flex rounded-full bg-[var(--color-moss)] px-6 py-3 text-sm font-medium text-white"
                                >
                                    Clear all filters
                                </button>
                            </div>
                        )}

                        {totalPages > 1 && (
                            <nav
                                className="mt-12 flex items-center justify-between border-t border-[var(--color-line)] pt-6"
                                aria-label="Product pages"
                            >
                                <button
                                    type="button"
                                    disabled={page <= 1}
                                    onClick={() => navigate({ page: page - 1 })}
                                    className="rounded-full border border-[var(--color-line)] bg-surface px-5 py-2.5 text-sm font-medium disabled:cursor-not-allowed disabled:opacity-40"
                                >
                                    Previous
                                </button>
                                <p className="text-sm text-[var(--color-muted)]">
                                    Page {page} of {totalPages}
                                </p>
                                <button
                                    type="button"
                                    disabled={page >= totalPages}
                                    onClick={() => navigate({ page: page + 1 })}
                                    className="rounded-full border border-[var(--color-line)] bg-surface px-5 py-2.5 text-sm font-medium disabled:cursor-not-allowed disabled:opacity-40"
                                >
                                    Next
                                </button>
                            </nav>
                        )}
                    </div>
                </div>
            </section>

            {drawerOpen && (
                <div className="fixed inset-0 z-40 lg:hidden" role="dialog" aria-modal="true" aria-label="Filters">
                    <button
                        type="button"
                        aria-label="Close filters"
                        className="absolute inset-0 h-full w-full bg-black/40"
                        onClick={() => setDrawerOpen(false)}
                    />
                    <div className="absolute inset-y-0 left-0 flex w-[85%] max-w-sm flex-col bg-[var(--color-paper)] shadow-xl">
                        <div className="flex items-center justify-between border-b border-[var(--color-line)] px-5 py-4">
                            <p className="font-serif text-2xl tracking-tight">Filters</p>
                            <button
                                type="button"
                                onClick={() => setDrawerOpen(false)}
                                aria-label="Close filters"
                                className="rounded-full border border-[var(--color-line)] px-3.5 py-1.5 text-sm"
                            >
                                Done
                            </button>
                        </div>
                        <div className="flex-1 overflow-y-auto px-5 py-5">{renderFilterControls('drawer')}</div>
                        <div className="border-t border-[var(--color-line)] px-5 py-4">
                            <button
                                type="button"
                                onClick={() => setDrawerOpen(false)}
                                className="w-full rounded-full bg-[var(--color-moss)] px-6 py-3.5 text-sm font-medium text-white"
                            >
                                Show {total} product{total === 1 ? '' : 's'}
                            </button>
                        </div>
                    </div>
                </div>
            )}
        </StoreLayout>
    );
}
