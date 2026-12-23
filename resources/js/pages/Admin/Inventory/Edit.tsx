import { Link, router } from '@inertiajs/react';
import InventorySourceForm from '../../../components/admin/InventorySourceForm';
import { dangerButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Channel, InventorySource } from '../../../types';

export default function Edit({
    source,
    channels,
    channelIds,
}: {
    source: InventorySource;
    channels: Channel[];
    channelIds: number[];
}) {
    function destroy() {
        if (!confirm(`Delete source "${source.name}"? Its stock moves to the default source.`)) return;
        router.delete(`/admin/inventory/sources/${source.id}`);
    }
    return (
        <AdminLayout title={`Edit ${source.name}`} active="inventory">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">Edit inventory source</h2>
                <div className="flex gap-2">
                    <Link href="/admin/inventory?tab=sources" className={secondaryButtonClass}>
                        Back
                    </Link>
                    {!source.is_default && (
                        <button type="button" onClick={destroy} className={dangerButtonClass}>
                            Delete
                        </button>
                    )}
                </div>
            </div>
            <InventorySourceForm source={source} channels={channels} channelIds={channelIds} />
        </AdminLayout>
    );
}
