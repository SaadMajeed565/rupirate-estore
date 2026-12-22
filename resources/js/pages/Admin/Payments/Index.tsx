import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Paginator, PaymentMethod } from '../../../types';

const BUILTIN = ['stripe', 'bank_transfer', 'cod', 'paddle'];

export default function Index({ methods }: { methods: Paginator<PaymentMethod> }) {
    function destroy(item: PaymentMethod) {
        if (!confirm(`Delete payment method "${item.title}"?`)) return;
        router.delete(`/admin/payments/${item.id}`, { preserveScroll: true });
    }
    return (
        <AdminLayout title="Payment methods" active="payments">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Payment methods</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">Enabled methods appear at checkout in this order. Offline orders stay pending until marked paid.</p>
                </div>
                <Link href="/admin/payments/create" className={primaryButtonClass}>New offline method</Link>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                <div className="overflow-x-auto">
                    <table className="w-full min-w-[700px] text-left text-sm">
                        <thead className="bg-[#faf8f4] text-xs uppercase tracking-wide text-[var(--color-muted)]">
                            <tr><th className="px-5 py-3 font-medium">Method</th><th className="px-5 py-3 font-medium">Kind</th><th className="px-5 py-3 font-medium">Status</th><th className="px-5 py-3 text-right font-medium">Actions</th></tr>
                        </thead>
                        <tbody>
                            {methods.data.map((item) => (
                                <tr key={item.id} className="border-t border-[var(--color-line)] hover:bg-[#fbfaf7]">
                                    <td className="px-5 py-4 font-medium">{item.title}<span className="block text-xs font-normal text-[var(--color-muted)]">{item.code}</span></td>
                                    <td className="px-5 py-4 capitalize">{item.kind}</td>
                                    <td className="px-5 py-4"><StatusBadge tone={item.is_enabled ? 'moss' : 'slate'}>{item.is_enabled ? 'Enabled' : 'Disabled'}</StatusBadge></td>
                                    <td className="px-5 py-4"><div className="flex justify-end gap-2">
                                        <Link href={`/admin/payments/${item.id}/edit`} className={secondaryButtonClass}>Edit</Link>
                                        {!BUILTIN.includes(item.code) && (
                                            <button type="button" className="inline-flex items-center justify-center rounded-[2px] border border-[#e5c9c2] bg-white px-3 py-2 text-sm font-medium text-[#b45443] hover:bg-[#fff7f5]" onClick={() => destroy(item)}>Delete</button>
                                        )}
                                    </div></td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            </div>
            <Pagination paginator={methods} />
        </AdminLayout>
    );
}
