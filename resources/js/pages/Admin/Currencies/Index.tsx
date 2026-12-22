import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Paginator, StoreCurrency } from '../../../types';

type Props = { currencies: Paginator<StoreCurrency> };

export default function Index({ currencies }: Props) {
    function destroy(item: StoreCurrency) {
        if (!confirm(`Delete currency "${item.code}"?`)) return;
        router.delete(`/admin/currencies/${item.id}`, { preserveScroll: true });
    }
    return (
        <AdminLayout title="Currencies" active="currencies">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Currencies</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">Display currencies converted from base-currency prices.</p>
                </div>
                <Link href="/admin/currencies/create" className={primaryButtonClass}>New currency</Link>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                {currencies.data.length === 0 ? (
                    <div className="px-6 py-14 text-center">
                        <p className="font-serif text-xl">Nothing here yet</p>
                        <Link href="/admin/currencies/create" className={`${primaryButtonClass} mt-6`}>New currency</Link>
                    </div>
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full min-w-[760px] text-left text-sm">
                            <thead className="bg-[#faf8f4] text-xs uppercase tracking-wide text-[var(--color-muted)]">
                                <tr><th className="px-5 py-3 font-medium">Currency</th><th className="px-5 py-3 font-medium">Code</th><th className="px-5 py-3 font-medium">Rate vs base</th><th className="px-5 py-3 font-medium">Status</th><th className="px-5 py-3 text-right font-medium">Actions</th></tr>
                            </thead>
                            <tbody>
                                {currencies.data.map((item) => (
                                    <tr key={item.id} className="border-t border-[var(--color-line)] hover:bg-[#fbfaf7]">
                                        <td className="px-5 py-4 font-medium">{item.name}{item.is_base ? ' (base)' : ''}</td>
                                        <td className="px-5 py-4">{item.code} {item.symbol}</td>
                                        <td className="px-5 py-4">{item.exchange_rate}</td>
                                        <td className="px-5 py-4"><StatusBadge tone={item.is_active ? 'moss' : 'slate'}>{item.is_active ? 'Active' : 'Inactive'}</StatusBadge></td>
                                        <td className="px-5 py-4"><div className="flex justify-end gap-2">
                                            <Link href={`/admin/currencies/${item.id}/edit`} className={secondaryButtonClass}>Edit</Link>
                                            <button type="button" className="inline-flex items-center justify-center rounded-[2px] border border-[#e5c9c2] bg-white px-3 py-2 text-sm font-medium text-[#b45443] hover:bg-[#fff7f5]" onClick={() => destroy(item)}>Delete</button>
                                        </div></td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </div>
            <Pagination paginator={currencies} />
        </AdminLayout>
    );
}
