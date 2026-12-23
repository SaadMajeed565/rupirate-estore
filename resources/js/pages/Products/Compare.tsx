import { Head, Link, router, usePage } from '@inertiajs/react';
import StoreLayout from '../../layouts/StoreLayout';
import { formatMoney } from '../../lib/money';
import type { CompareEntry, SharedProps } from '../../types';

type Props = {
    entries: CompareEntry[];
    attributeRows: { name: string; values: (string | null)[] }[];
};

export function CompareSection({ entries, attributeRows }: Props) {
    const { currency, exchangeRate } = usePage<SharedProps>().props;
    return (
        <>
            {entries.length === 0 ? (
                <div className="mt-6 rounded-[2px] border border-dashed border-[var(--color-line)] bg-surface px-8 py-16 text-center">
                    <p className="font-serif text-2xl">Nothing to compare yet.</p>
                    <p className="mt-2 text-sm text-[var(--color-muted)]">Use “Add to compare” on a product page.</p>
                    <Link
                        href="/products"
                        className="mt-6 inline-flex rounded-full bg-[var(--color-moss)] px-6 py-3 text-sm font-medium text-white"
                    >
                        Browse products
                    </Link>
                </div>
            ) : (
                <div className="mt-6 overflow-x-auto rounded-[2px] border border-[var(--color-line)] bg-surface">
                    <table className="w-full min-w-[720px] text-left text-sm">
                        <thead>
                            <tr className="border-b border-[var(--color-line)]">
                                <th className="w-44 px-5 py-4 font-medium text-[var(--color-muted)]">Product</th>
                                {entries.map((entry) => (
                                    <th key={entry.id} className="px-5 py-4 align-top">
                                        {entry.product.image_url && (
                                            <img
                                                src={entry.product.image_url}
                                                alt=""
                                                className="mb-3 h-28 w-24 rounded-[2px] object-cover"
                                            />
                                        )}
                                        <Link
                                            href={`/products/${entry.product.slug}`}
                                            className="font-medium hover:underline"
                                        >
                                            {entry.product.name}
                                        </Link>
                                        <button
                                            type="button"
                                            onClick={() =>
                                                router.delete(`/compare/${entry.id}`, { preserveScroll: true })
                                            }
                                            className="mt-2 block text-xs text-danger hover:underline"
                                        >
                                            Remove
                                        </button>
                                    </th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            <tr className="border-b border-[var(--color-line)]">
                                <td className="px-5 py-3 text-[var(--color-muted)]">Price</td>
                                {entries.map((entry) => (
                                    <td key={entry.id} className="px-5 py-3 font-medium">
                                        {formatMoney(entry.product.price_cents, currency, exchangeRate)}
                                    </td>
                                ))}
                            </tr>
                            <tr className="border-b border-[var(--color-line)]">
                                <td className="px-5 py-3 text-[var(--color-muted)]">Rating</td>
                                {entries.map((entry) => (
                                    <td key={entry.id} className="px-5 py-3">
                                        {entry.rating.count > 0
                                            ? `${entry.rating.average.toFixed(1)} ★ (${entry.rating.count} reviews)`
                                            : 'No reviews yet'}
                                    </td>
                                ))}
                            </tr>
                            <tr className="border-b border-[var(--color-line)]">
                                <td className="px-5 py-3 text-[var(--color-muted)]">Availability</td>
                                {entries.map((entry) => (
                                    <td key={entry.id} className="px-5 py-3">
                                        {entry.product.stock > 0 ? `In stock (${entry.product.stock})` : 'Out of stock'}
                                    </td>
                                ))}
                            </tr>
                            {attributeRows.map((row) => (
                                <tr key={row.name} className="border-b border-[var(--color-line)] last:border-b-0">
                                    <td className="px-5 py-3 text-[var(--color-muted)]">{row.name}</td>
                                    {row.values.map((value, index) => (
                                        <td key={index} className="px-5 py-3">
                                            {value ?? '—'}
                                        </td>
                                    ))}
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </>
    );
}

export default function Compare(props: Props) {
    return (
        <StoreLayout>
            <Head title="Compare products" />
            <div className="mx-auto max-w-7xl px-5 py-14 sm:px-8">
                <h1 className="font-serif text-4xl tracking-tight">Compare products</h1>
                <CompareSection {...props} />
            </div>
        </StoreLayout>
    );
}
