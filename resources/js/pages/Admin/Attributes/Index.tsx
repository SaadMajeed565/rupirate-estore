import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, inputClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Paginator, CatalogAttribute } from '../../../types';

type Props = { attributes: Paginator<CatalogAttribute>; filters: { q?: string | null; kind?: string | null; sort?: string | null } };
const kinds = ['text', 'textarea', 'select', 'multiselect', 'boolean', 'price', 'date', 'image', 'file'];

export default function Index({ attributes, filters }: Props) {
    const q = filters.q ?? '';
    const kind = filters.kind ?? '';
    const sort = filters.sort ?? 'position';
    function apply(next: Partial<{ q: string; kind: string; sort: string }>) {
        router.get('/admin/attributes', { q, kind, sort, ...next }, { preserveState: true, preserveScroll: true, replace: true });
    }
    function destroy(attribute: CatalogAttribute) {
        if (!confirm(`Delete attribute "${attribute.name}"? Its options will be removed.`)) return;
        router.delete(`/admin/attributes/${attribute.id}`, { preserveScroll: true });
    }
    return (
        <AdminLayout title="Attributes" active="attributes">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Attributes</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">Reusable product attributes and their options.</p>
                </div>
                <Link href="/admin/attributes/create" className={primaryButtonClass}>New attribute</Link>
            </div>
            <div className={`${cardClass} mb-6 p-5`}>
                <form className="grid gap-3 md:grid-cols-[1fr_180px_180px_auto]" onSubmit={(e) => { e.preventDefault(); apply({ q: new FormData(e.currentTarget).get('q')?.toString() ?? '' }); }}>
                    <input name="q" defaultValue={q} placeholder="Search name or code..." className={inputClass} />
                    <select value={kind} onChange={(e) => apply({ kind: e.target.value })} className={`${inputClass} bg-white`}>
                        <option value="">All types</option>
                        {kinds.map((k) => <option key={k} value={k}>{k}</option>)}
                    </select>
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
                {attributes.data.length === 0 ? (
                    <div className="px-6 py-14 text-center">
                        <p className="font-serif text-xl">No attributes found</p>
                        <p className="mx-auto mt-2 max-w-sm text-sm text-[var(--color-muted)]">Create attributes like color or size to structure your catalog.</p>
                        <Link href="/admin/attributes/create" className={`${primaryButtonClass} mt-6`}>Create attribute</Link>
                    </div>
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full min-w-[820px] text-left text-sm">
                            <thead className="bg-[#faf8f4] text-xs uppercase tracking-wide text-[var(--color-muted)]">
                                <tr><th className="px-5 py-3 font-medium">Attribute</th><th className="px-5 py-3 font-medium">Type</th><th className="px-5 py-3 font-medium">Options</th><th className="px-5 py-3 font-medium">Flags</th><th className="px-5 py-3 text-right font-medium">Actions</th></tr>
                            </thead>
                            <tbody>
                                {attributes.data.map((attribute) => (
                                    <tr key={attribute.id} className="border-t border-[var(--color-line)] hover:bg-[#fbfaf7]">
                                        <td className="px-5 py-4"><p className="font-medium">{attribute.name}</p><p className="mt-0.5 text-xs text-[var(--color-muted)]">{attribute.code}</p></td>
                                        <td className="px-5 py-4 capitalize">{attribute.kind}</td>
                                        <td className="px-5 py-4">{attribute.options_count ?? 0}</td>
                                        <td className="px-5 py-4"><div className="flex flex-wrap gap-1.5">
                                            {attribute.is_configurable && <StatusBadge tone="moss">configurable</StatusBadge>}
                                            {attribute.is_filterable && <StatusBadge tone="sky">filterable</StatusBadge>}
                                            {attribute.is_required && <StatusBadge tone="amber">required</StatusBadge>}
                                        </div></td>
                                        <td className="px-5 py-4"><div className="flex justify-end gap-2">
                                            <Link href={`/admin/attributes/${attribute.id}/edit`} className={secondaryButtonClass}>Edit</Link>
                                            <button type="button" className="inline-flex items-center justify-center rounded-[2px] border border-[#e5c9c2] bg-white px-3 py-2 text-sm font-medium text-[#b45443] hover:bg-[#fff7f5]" onClick={() => destroy(attribute)}>Delete</button>
                                        </div></td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </div>
            <Pagination paginator={attributes} />
        </AdminLayout>
    );
}
