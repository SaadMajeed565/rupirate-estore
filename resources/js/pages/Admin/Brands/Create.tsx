import { Link } from '@inertiajs/react';
import BrandForm from '../../../components/admin/BrandForm';
import { secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';

export default function Create() {
    return (
        <AdminLayout title="New brand" active="brands">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">New brand</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">Add a maker your customers can shop by.</p>
                </div>
                <Link href="/admin/brands" className={secondaryButtonClass}>Back to brands</Link>
            </div>
            <BrandForm />
        </AdminLayout>
    );
}
