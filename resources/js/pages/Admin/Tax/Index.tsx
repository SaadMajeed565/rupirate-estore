import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Paginator, TaxCategory } from '../../../types';

type Props = { taxCategories: Paginator<TaxCategory> };

export default function Index({ taxCategories }: Props) {
    function destroy(item: TaxCategory) {
        if (!confirm(`Delete tax category "${item.name}"? Products using it become untaxed.`)) return;
        router.delete(`/admin/tax/${item.id}`, { preserveScroll: true });
    }
    return (
        <AdminLayout title="Tax categories" active="tax">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Tax categories</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">Tax categories and their rates by country, state and postcode.</p>
                </div>
                <Link href="/admin/tax/create" className={primaryButtonClass}>New tax category</Link>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                {taxCategories.data.length === 0 ? (
                    <div className="px-6 py-14 text-center">
                        <p className="font-serif text-xl">Nothing here yet</p>
                        <Link href="/admin/tax/create" className={`${primaryButtonClass} mt-6`}>New tax category</Link>
                    </div>
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full min-w-[760px] text-left text-sm">
                            <thead className="bg-[#faf8f4] text-xs uppercase tracking-wide text-[var(--color-muted)]">
                                <tr><th className="px-5 py-3 font-medium">Category</th><th className="px-5 py-3 font-medium">Code</th><th className="px-5 py-3 font-medium">Description</th><th className="px-5 py-3 text-right font-medium">Actions</th></tr>
                            </thead>
                            <tbody>
                                {taxCategories.data.map((item) => (
                                    <tr key={item.id} className="border-t border-[var(--color-line)] hover:bg-[#fbfaf7]">
                                        <td className="px-5 py-4 font-medium">{item.name}</td>
                                        <td className="px-5 py-4">{item.code}</td>
                                        <td className="px-5 py-4">{item.description ?? '—'}</td>
                                        <td className="px-5 py-4"><div className="flex justify-end gap-2">
                                            <Link href={`/admin/tax/${item.id}/edit`} className={secondaryButtonClass}>Edit</Link>
                                            <button type="button" className="inline-flex items-center justify-center rounded-[2px] border border-[#e5c9c2] bg-white px-3 py-2 text-sm font-medium text-[#b45443] hover:bg-[#fff7f5]" onClick={() => destroy(item)}>Delete</button>
                                        </div></td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </div>
            <Pagination paginator={taxCategories} />
        </AdminLayout>
    );
}
