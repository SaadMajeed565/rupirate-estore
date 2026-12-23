import { Link } from '@inertiajs/react';
import AttributeForm from '../../../components/admin/AttributeForm';
import { secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';

export default function Create() {
    return (
        <AdminLayout title="New attribute" active="catalog-structure">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">New attribute</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">Define the attribute and its options.</p>
                </div>
                <Link href="/admin/catalog-structure?tab=attributes" className={secondaryButtonClass}>
                    Back to attributes
                </Link>
            </div>
            <AttributeForm />
        </AdminLayout>
    );
}
