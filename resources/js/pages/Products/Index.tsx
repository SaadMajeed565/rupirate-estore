import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { ProductCard } from '../../components/ProductCard';
import StoreLayout from '../../layouts/StoreLayout';
import type { Category, Product } from '../../types';

type Props = {
    products: Product[];
    categories: Category[];
    filters?: { category?: string; q?: string; sort?: string } | null;
};

export default function ProductsIndex({ products, categories, filters }: Props) {
    const activeCategory = filters?.category ?? '';
    const [q, setQ] = useState(filters?.q ?? '');
    const sort = filters?.sort ?? '';

    function navigate(overrides: { category?: string; q?: string; sort?: string }) {
        const params = {
            category: overrides.category ?? activeCategory,
            q: overrides.q ?? q,
            sort: overrides.sort ?? sort,
        };
        const clean: Record<string, string> = {};
        if (params.category) clean.category = params.category;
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
                            <ProductCard key={product.id} product={product} />
                        ))}
                    </div>
                ) : (
                    <div className="mt-12 rounded-[2px] border border-dashed border-[var(--color-line)] bg-white px-8 py-16 text-center">
                        <p className="font-serif text-3xl tracking-tight">No products found.</p>
                        <p className="mt-3 text-sm leading-7 text-[var(--color-muted)]">
                            Try another category, or add products to your catalog.
                        </p>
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
