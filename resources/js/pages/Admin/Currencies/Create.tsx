import { Link } from '@inertiajs/react';
import CurrencyForm from '../../../components/admin/CurrencyForm';
import { secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';


export default function Create() {
    return (
        <AdminLayout title="New currency" active="currencies">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">New currency</h2>
                <Link href="/admin/currencies" className={secondaryButtonClass}>Back</Link>
            </div>
            <CurrencyForm />
        </AdminLayout>
    );
}
