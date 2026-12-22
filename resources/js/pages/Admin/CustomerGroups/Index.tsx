import { Link, router } from '@inertiajs/react';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { CustomerGroup } from '../../../types';

export default function Index({ groups }: { groups: CustomerGroup[] }) {
    function destroy(group: CustomerGroup) {
        if (!confirm(`Delete group "${group.name}"? Members fall back to the default group.`)) return;
        router.delete(`/admin/customer-groups/${group.id}`, { preserveScroll: true });
    }
    return (
        <AdminLayout title="Customer groups" active="customer-groups">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl">Customer groups</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Segment customers and give each group its own product prices. Guests use the default group.
                    </p>
                </div>
                <Link href="/admin/customer-groups/create" className={primaryButtonClass}>New group</Link>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                <div className="overflow-x-auto">
                    <table className="w-full min-w-[760px] text-left text-sm">
                        <thead className="bg-[#faf8f4] text-xs uppercase tracking-wide text-[var(--color-muted)]">
                            <tr>
                                <th className="px-5 py-3 font-medium">Group</th>
                                <th className="px-5 py-3 font-medium">Members</th>
                                <th className="px-5 py-3 font-medium">Price rules</th>
                                <th className="px-5 py-3 font-medium">Status</th>
                                <th className="px-5 py-3 text-right font-medium">Actions</th>
                            </tr>
                        </thead>
                        <tbody>
                            {groups.map((group) => (
                                <tr key={group.id} className="border-t border-[var(--color-line)] hover:bg-[#fbfaf7]">
                                    <td className="px-5 py-4">
                                        <p className="font-medium">{group.name}</p>
                                        <p className="mt-0.5 text-xs text-[var(--color-muted)]">{group.code}</p>
                                    </td>
                                    <td className="px-5 py-4">{group.members_count ?? 0}</td>
                                    <td className="px-5 py-4">{group.prices_count ?? 0}</td>
                                    <td className="px-5 py-4">
                                        {group.is_default ? <StatusBadge tone="moss">Default</StatusBadge> : <StatusBadge tone="slate">Segment</StatusBadge>}
                                    </td>
                                    <td className="px-5 py-4">
                                        <div className="flex justify-end gap-2">
                                            <Link href={`/admin/customer-groups/${group.id}/edit`} className={secondaryButtonClass}>Edit</Link>
                                            {!group.is_default && (
                                                <button type="button" onClick={() => destroy(group)} className="inline-flex items-center justify-center rounded-[2px] border border-[#e5c9c2] bg-white px-3 py-2 text-sm font-medium text-[#b45443] hover:bg-[#fff7f5]">
                                                    Delete
                                                </button>
                                            )}
                                        </div>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            </div>
        </AdminLayout>
    );
}
