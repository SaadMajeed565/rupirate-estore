import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatMoney } from '../../../lib/money';
import type { Paginator, ShippingMethod, ShippingZone } from '../../../types';

type Props = { methods: Paginator<ShippingMethod>; zones: ShippingZone[] };

export default function Index({ methods, zones }: Props) {
    const zoneName = (id?: number | null) => zones.find((z) => z.id === id)?.name ?? 'Everywhere';
    function destroy(item: ShippingMethod) {
        if (!confirm(`Delete shipping method "${item.title}"?`)) return;
        router.delete(`/admin/shipping/${item.id}`, { preserveScroll: true });
    }
    return (
        <AdminLayout title="Shipping methods" active="shipping">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Shipping methods</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">Flat, free-over, weight, per-item and pickup rates, optionally limited to a zone.</p>
                </div>
                <Link href="/admin/shipping/create" className={primaryButtonClass}>New shipping method</Link>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                {methods.data.length === 0 ? (
                    <div className="px-6 py-14 text-center">
                        <p className="font-serif text-xl">Nothing here yet</p>
                        <Link href="/admin/shipping/create" className={`${primaryButtonClass} mt-6`}>New shipping method</Link>
                    </div>
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full min-w-[760px] text-left text-sm">
                            <thead className="bg-[#faf8f4] text-xs uppercase tracking-wide text-[var(--color-muted)]">
                                <tr><th className="px-5 py-3 font-medium">Method</th><th className="px-5 py-3 font-medium">Kind</th><th className="px-5 py-3 font-medium">Zone</th><th className="px-5 py-3 font-medium">Amount</th><th className="px-5 py-3 font-medium">Status</th><th className="px-5 py-3 text-right font-medium">Actions</th></tr>
                            </thead>
                            <tbody>
                                {methods.data.map((item) => (
                                    <tr key={item.id} className="border-t border-[var(--color-line)] hover:bg-[#fbfaf7]">
                                        <td className="px-5 py-4 font-medium">{item.title}<span className="block text-xs font-normal text-[var(--color-muted)]">{item.code}</span></td>
                                        <td className="px-5 py-4 capitalize">{item.kind.replace('_', ' ')}</td>
                                        <td className="px-5 py-4">{zoneName(item.shipping_zone_id)}</td>
                                        <td className="px-5 py-4">{item.kind === 'free' ? 'Free' : item.kind === 'weight' ? 'By weight' : formatMoney(item.amount_cents)}</td>
                                        <td className="px-5 py-4"><StatusBadge tone={item.is_active ? 'moss' : 'slate'}>{item.is_active ? 'Active' : 'Inactive'}</StatusBadge></td>
                                        <td className="px-5 py-4"><div className="flex justify-end gap-2">
                                            <Link href={`/admin/shipping/${item.id}/edit`} className={secondaryButtonClass}>Edit</Link>
                                            <button type="button" className="inline-flex items-center justify-center rounded-[2px] border border-[#e5c9c2] bg-white px-3 py-2 text-sm font-medium text-[#b45443] hover:bg-[#fff7f5]" onClick={() => destroy(item)}>Delete</button>
                                        </div></td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </div>
            <Pagination paginator={methods} />
        </AdminLayout>
    );
}
