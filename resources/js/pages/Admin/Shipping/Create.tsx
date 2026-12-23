import { Link } from '@inertiajs/react';
import ShippingMethodForm from '../../../components/admin/ShippingMethodForm';
import { secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { ShippingZone } from '../../../types';

export default function Create({ zones }: { zones: ShippingZone[] }) {
    return (
        <AdminLayout title="New shipping method" active="shipping">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">New shipping method</h2>
                <Link href="/admin/shipping" className={secondaryButtonClass}>
                    Back
                </Link>
            </div>
            <ShippingMethodForm zones={zones} />
        </AdminLayout>
    );
}
