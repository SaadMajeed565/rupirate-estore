import { Link } from '@inertiajs/react';
import InventorySourceForm from '../../../components/admin/InventorySourceForm';
import { secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Channel } from '../../../types';

export default function Create({ channels }: { channels: Channel[] }) {
    return (
        <AdminLayout title="New inventory source" active="inventory">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">New warehouse</h2>
                <Link href="/admin/inventory?tab=sources" className={secondaryButtonClass}>
                    Back
                </Link>
            </div>
            <InventorySourceForm channels={channels} />
        </AdminLayout>
    );
}
