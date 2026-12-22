import { Link } from '@inertiajs/react';
import TaxForm from '../../../components/admin/TaxForm';
import { secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';


export default function Create() {
    return (
        <AdminLayout title="New tax category" active="tax">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">New tax category</h2>
                <Link href="/admin/tax" className={secondaryButtonClass}>Back</Link>
            </div>
            <TaxForm />
        </AdminLayout>
    );
}
