import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, inputClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Paginator, Brand } from '../../../types';

type Props = { brands: Paginator<Brand>; filters: { q?: string | null; status?: string | null; sort?: string | null } };

export default function Index({ brands, filters }: Props) {
    const q = filters.q ?? '';
    const status = filters.status ?? '';
    const sort = filters.sort ?? 'name';
    function apply(next: Partial<{ q: string; status: string; sort: string }>) {
        router.get('/admin/brands', { q, status, sort, ...next }, { preserveState: true, preserveScroll: true, replace: true });
    }
    function destroy(brand: Brand) {
        if (!confirm(`Delete brand "${brand.name}"? Its products keep selling; their brand is cleared.`)) return;
        router.delete(`/admin/brands/${brand.slug}`, { preserveScroll: true });
    }
    return (
        <AdminLayout title="Brands" active="brands">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Brands</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">Makers your customers can shop by.</p>
                </div>
                <Link href="/admin/brands/create" className={primaryButtonClass}>New brand</Link>
            </div>
            <div className={`${cardClass} mb-6 p-5`}>
                <form className="grid gap-3 md:grid-cols-[1fr_180px_180px_auto]" onSubmit={(e) => { e.preventDefault(); apply({ q: new FormData(e.currentTarget).get('q')?.toString() ?? '' }); }}>
                    <input name="q" defaultValue={q} placeholder="Search name or slug..." className={inputClass} />
                    <select value={status} onChange={(e) => apply({ status: e.target.value })} className={`${inputClass} bg-white`}>
                        <option value="">All statuses</option>
                        <option value="active">Active</option>
                        <option value="inactive">Inactive</option>
                    </select>
                    <select value={sort} onChange={(e) => apply({ sort: e.target.value })} className={`${inputClass} bg-white`}>
                        <option value="name">Name</option>
                        <option value="products">Most products</option>
                        <option value="newest">Newest</option>
                        <option value="oldest">Oldest</option>
                    </select>
                    <button type="submit" className={secondaryButtonClass}>Search</button>
                </form>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                {brands.data.length === 0 ? (
                    <div className="px-6 py-14 text-center">
                        <p className="font-serif text-xl">No brands found</p>
                        <p className="mx-auto mt-2 max-w-sm text-sm text-[var(--color-muted)]">Create brands so customers can shop by maker.</p>
                        <Link href="/admin/brands/create" className={`${primaryButtonClass} mt-6`}>Create brand</Link>
                    </div>
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full min-w-[760px] text-left text-sm">
                            <thead className="bg-[#faf8f4] text-xs uppercase tracking-wide text-[var(--color-muted)]">
                                <tr><th className="px-5 py-3 font-medium">Brand</th><th className="px-5 py-3 font-medium">Products</th><th className="px-5 py-3 font-medium">Status</th><th className="px-5 py-3 text-right font-medium">Actions</th></tr>
                            </thead>
                            <tbody>
                                {brands.data.map((brand) => (
                                    <tr key={brand.id} className="border-t border-[var(--color-line)] hover:bg-[#fbfaf7]">
                                        <td className="px-5 py-4"><p className="font-medium">{brand.name}</p><p className="mt-0.5 text-xs text-[var(--color-muted)]">{brand.slug}</p></td>
                                        <td className="px-5 py-4">{brand.products_count ?? 0}</td>
                                        <td className="px-5 py-4"><StatusBadge tone={brand.is_active ? 'moss' : 'slate'}>{brand.is_active ? 'Active' : 'Inactive'}</StatusBadge></td>
                                        <td className="px-5 py-4"><div className="flex justify-end gap-2">
                                            <Link href={`/admin/brands/${brand.slug}/edit`} className={secondaryButtonClass}>Edit</Link>
                                            <button type="button" className="inline-flex items-center justify-center rounded-[2px] border border-[#e5c9c2] bg-white px-3 py-2 text-sm font-medium text-[#b45443] hover:bg-[#fff7f5]" onClick={() => destroy(brand)}>Delete</button>
                                        </div></td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </div>
            <Pagination paginator={brands} />
        </AdminLayout>
    );
}
