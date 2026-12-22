import { Link, router } from '@inertiajs/react';
import ShippingZoneForm from '../../../components/admin/ShippingZoneForm';
import { dangerButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { ShippingZone, ShippingZoneRegion } from '../../../types';

export default function Edit({ zone, regions }: { zone: ShippingZone; regions: ShippingZoneRegion[] }) {
    function destroy() {
        if (!confirm('Delete this shipping zone?')) return;
        router.delete(`/admin/shipping-zones/${zone.id}`);
    }
    return (
        <AdminLayout title={`Edit ${zone.name}`} active="shipping-zones">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">Edit shipping zone</h2>
                <div className="flex gap-2">
                    <Link href="/admin/shipping-zones" className={secondaryButtonClass}>Back</Link>
                    <button type="button" onClick={destroy} className={dangerButtonClass}>Delete</button>
                </div>
            </div>
            <ShippingZoneForm zone={zone} regions={regions} />
        </AdminLayout>
    );
}
