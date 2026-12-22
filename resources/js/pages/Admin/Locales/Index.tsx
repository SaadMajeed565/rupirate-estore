import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Paginator, StoreLocale } from '../../../types';

type Props = { locales: Paginator<StoreLocale> };

export default function Index({ locales }: Props) {
    function destroy(item: StoreLocale) {
        if (!confirm(`Delete locale "${item.name}" and its translations?`)) return;
        router.delete(`/admin/locales/${item.id}`, { preserveScroll: true });
    }
    return (
        <AdminLayout title="Locales" active="locales">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Locales</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">Languages the storefront can be browsed in.</p>
                </div>
                <Link href="/admin/locales/create" className={primaryButtonClass}>New locale</Link>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                {locales.data.length === 0 ? (
                    <div className="px-6 py-14 text-center">
                        <p className="font-serif text-xl">Nothing here yet</p>
                        <Link href="/admin/locales/create" className={`${primaryButtonClass} mt-6`}>New locale</Link>
                    </div>
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full min-w-[760px] text-left text-sm">
                            <thead className="bg-[#faf8f4] text-xs uppercase tracking-wide text-[var(--color-muted)]">
                                <tr><th className="px-5 py-3 font-medium">Locale</th><th className="px-5 py-3 font-medium">Code</th><th className="px-5 py-3 font-medium">Direction</th><th className="px-5 py-3 font-medium">Status</th><th className="px-5 py-3 text-right font-medium">Actions</th></tr>
                            </thead>
                            <tbody>
                                {locales.data.map((item) => (
                                    <tr key={item.id} className="border-t border-[var(--color-line)] hover:bg-[#fbfaf7]">
                                        <td className="px-5 py-4 font-medium">{item.name}{item.is_default ? ' (default)' : ''}</td>
                                        <td className="px-5 py-4">{item.code}</td>
                                        <td className="px-5 py-4">{item.direction}</td>
                                        <td className="px-5 py-4"><StatusBadge tone={item.is_active ? 'moss' : 'slate'}>{item.is_active ? 'Active' : 'Inactive'}</StatusBadge></td>
                                        <td className="px-5 py-4"><div className="flex justify-end gap-2">
                                            <Link href={`/admin/locales/${item.id}/edit`} className={secondaryButtonClass}>Edit</Link>
                                            <button type="button" className="inline-flex items-center justify-center rounded-[2px] border border-[#e5c9c2] bg-white px-3 py-2 text-sm font-medium text-[#b45443] hover:bg-[#fff7f5]" onClick={() => destroy(item)}>Delete</button>
                                        </div></td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </div>
            <Pagination paginator={locales} />
        </AdminLayout>
    );
}
