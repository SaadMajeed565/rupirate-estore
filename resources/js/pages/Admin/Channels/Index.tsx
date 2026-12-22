import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Paginator, Channel } from '../../../types';

type Props = { channels: Paginator<Channel> };

export default function Index({ channels }: Props) {
    function destroy(item: Channel) {
        if (!confirm(`Delete channel "${item.name}"?`)) return;
        router.delete(`/admin/channels/${item.id}`, { preserveScroll: true });
    }
    return (
        <AdminLayout title="Channels" active="channels">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Channels</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">Storefronts with their own hostname, language, currency and catalog.</p>
                </div>
                <Link href="/admin/channels/create" className={primaryButtonClass}>New channel</Link>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                {channels.data.length === 0 ? (
                    <div className="px-6 py-14 text-center">
                        <p className="font-serif text-xl">Nothing here yet</p>
                        <Link href="/admin/channels/create" className={`${primaryButtonClass} mt-6`}>New channel</Link>
                    </div>
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full min-w-[760px] text-left text-sm">
                            <thead className="bg-[#faf8f4] text-xs uppercase tracking-wide text-[var(--color-muted)]">
                                <tr><th className="px-5 py-3 font-medium">Channel</th><th className="px-5 py-3 font-medium">Hostname</th><th className="px-5 py-3 font-medium">Defaults</th><th className="px-5 py-3 font-medium">Status</th><th className="px-5 py-3 text-right font-medium">Actions</th></tr>
                            </thead>
                            <tbody>
                                {channels.data.map((item) => (
                                    <tr key={item.id} className="border-t border-[var(--color-line)] hover:bg-[#fbfaf7]">
                                        <td className="px-5 py-4"><p className="font-medium">{item.name}{item.is_default ? ' (default)' : ''}</p><p className="mt-0.5 text-xs text-[var(--color-muted)]">{item.code}</p></td>
                                        <td className="px-5 py-4">{item.hostname ?? '—'}</td>
                                        <td className="px-5 py-4">{item.default_locale_code ?? 'store locale'} · {item.default_currency_code ?? 'base currency'}</td>
                                        <td className="px-5 py-4"><StatusBadge tone={item.is_active ? 'moss' : 'slate'}>{item.is_active ? 'Active' : 'Inactive'}</StatusBadge></td>
                                        <td className="px-5 py-4"><div className="flex justify-end gap-2">
                                            <Link href={`/admin/channels/${item.id}/edit`} className={secondaryButtonClass}>Edit</Link>
                                            <button type="button" className="inline-flex items-center justify-center rounded-[2px] border border-[#e5c9c2] bg-white px-3 py-2 text-sm font-medium text-[#b45443] hover:bg-[#fff7f5]" onClick={() => destroy(item)}>Delete</button>
                                        </div></td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </div>
            <Pagination paginator={channels} />
        </AdminLayout>
    );
}
