import { Link } from '@inertiajs/react';
import PaymentMethodForm from '../../../components/admin/PaymentMethodForm';
import { secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';

export default function Create() {
    return (
        <AdminLayout title="New payment method" active="payments">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">New offline payment method</h2>
                <Link href="/admin/payments" className={secondaryButtonClass}>Back</Link>
            </div>
            <PaymentMethodForm />
        </AdminLayout>
    );
}
