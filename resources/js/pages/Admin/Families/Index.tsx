import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, inputClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Paginator, AttributeFamily } from '../../../types';

type Props = { families: Paginator<AttributeFamily>; filters: { q?: string | null; sort?: string | null } };

export default function Index({ families, filters }: Props) {
    const q = filters.q ?? '';
    const sort = filters.sort ?? 'position';
    function apply(next: Partial<{ q: string; sort: string }>) {
        router.get('/admin/families', { q, sort, ...next }, { preserveState: true, preserveScroll: true, replace: true });
    }
    function destroy(family: AttributeFamily) {
        if (!confirm(`Delete family "${family.name}"? Products keep selling; their family is cleared.`)) return;
        router.delete(`/admin/families/${family.id}`, { preserveScroll: true });
    }
    return (
        <AdminLayout title="Attribute families" active="families">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Attribute families</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">Groups of attributes for each kind of product.</p>
                </div>
                <Link href="/admin/families/create" className={primaryButtonClass}>New family</Link>
            </div>
            <div className={`${cardClass} mb-6 p-5`}>
                <form className="grid gap-3 md:grid-cols-[1fr_180px_auto]" onSubmit={(e) => { e.preventDefault(); apply({ q: new FormData(e.currentTarget).get('q')?.toString() ?? '' }); }}>
                    <input name="q" defaultValue={q} placeholder="Search name or code..." className={inputClass} />
                    <select value={sort} onChange={(e) => apply({ sort: e.target.value })} className={`${inputClass} bg-white`}>
                        <option value="position">Position</option>
                        <option value="name">Name</option>
                        <option value="newest">Newest</option>
                        <option value="oldest">Oldest</option>
                    </select>
                    <button type="submit" className={secondaryButtonClass}>Search</button>
                </form>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                {families.data.length === 0 ? (
                    <div className="px-6 py-14 text-center">
                        <p className="font-serif text-xl">No families found</p>
                        <p className="mx-auto mt-2 max-w-sm text-sm text-[var(--color-muted)]">Create a family to group the attributes a product type uses.</p>
                        <Link href="/admin/families/create" className={`${primaryButtonClass} mt-6`}>Create family</Link>
                    </div>
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full min-w-[720px] text-left text-sm">
                            <thead className="bg-[#faf8f4] text-xs uppercase tracking-wide text-[var(--color-muted)]">
                                <tr><th className="px-5 py-3 font-medium">Family</th><th className="px-5 py-3 font-medium">Attributes</th><th className="px-5 py-3 font-medium">Position</th><th className="px-5 py-3 text-right font-medium">Actions</th></tr>
                            </thead>
                            <tbody>
                                {families.data.map((family) => (
                                    <tr key={family.id} className="border-t border-[var(--color-line)] hover:bg-[#fbfaf7]">
                                        <td className="px-5 py-4"><p className="font-medium">{family.name}</p><p className="mt-0.5 text-xs text-[var(--color-muted)]">{family.code}</p></td>
                                        <td className="px-5 py-4">{family.attributes_count ?? 0}</td>
                                        <td className="px-5 py-4">{family.position ?? 0}</td>
                                        <td className="px-5 py-4"><div className="flex justify-end gap-2">
                                            <Link href={`/admin/families/${family.id}/edit`} className={secondaryButtonClass}>Edit</Link>
                                            <button type="button" className="inline-flex items-center justify-center rounded-[2px] border border-[#e5c9c2] bg-white px-3 py-2 text-sm font-medium text-[#b45443] hover:bg-[#fff7f5]" onClick={() => destroy(family)}>Delete</button>
                                        </div></td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </div>
            <Pagination paginator={families} />
        </AdminLayout>
    );
}
