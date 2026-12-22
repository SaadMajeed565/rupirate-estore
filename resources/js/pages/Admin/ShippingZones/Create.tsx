import { Link } from '@inertiajs/react';
import ShippingZoneForm from '../../../components/admin/ShippingZoneForm';
import { secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';

export default function Create() {
    return (
        <AdminLayout title="New shipping zone" active="shipping-zones">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">New shipping zone</h2>
                <Link href="/admin/shipping-zones" className={secondaryButtonClass}>Back</Link>
            </div>
            <ShippingZoneForm />
        </AdminLayout>
    );
}
