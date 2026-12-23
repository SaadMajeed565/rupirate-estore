import { Link, router } from '@inertiajs/react';
import ShippingMethodForm from '../../../components/admin/ShippingMethodForm';
import { dangerButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { ShippingMethod, ShippingRateTier, ShippingZone } from '../../../types';

type Props = { method: ShippingMethod; zones: ShippingZone[]; tiers: ShippingRateTier[] };

export default function Edit({ method, zones, tiers }: Props) {
    function destroy() {
        if (!confirm('Delete this shipping method?')) return;
        router.delete(`/admin/shipping/${method.id}`);
    }
    return (
        <AdminLayout title={`Edit ${method.title}`} active="shipping">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">Edit shipping method</h2>
                <div className="flex gap-2">
                    <Link href="/admin/shipping" className={secondaryButtonClass}>
                        Back
                    </Link>
                    <button type="button" onClick={destroy} className={dangerButtonClass}>
                        Delete
                    </button>
                </div>
            </div>
            <ShippingMethodForm method={method} zones={zones} tiers={tiers} />
        </AdminLayout>
    );
}
