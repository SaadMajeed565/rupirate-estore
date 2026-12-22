import { Link, router } from '@inertiajs/react';
import PaymentMethodForm from '../../../components/admin/PaymentMethodForm';
import { dangerButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { PaymentMethod } from '../../../types';

const BUILTIN = ['stripe', 'bank_transfer', 'cod', 'paddle'];

export default function Edit({ method }: { method: PaymentMethod }) {
    function destroy() {
        if (!confirm('Delete this payment method?')) return;
        router.delete(`/admin/payments/${method.id}`);
    }
    return (
        <AdminLayout title={`Edit ${method.title}`} active="payments">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">Edit payment method</h2>
                <div className="flex gap-2">
                    <Link href="/admin/payments" className={secondaryButtonClass}>Back</Link>
                    {!BUILTIN.includes(method.code) && (
                        <button type="button" onClick={destroy} className={dangerButtonClass}>Delete</button>
                    )}
                </div>
            </div>
            <PaymentMethodForm method={method} />
        </AdminLayout>
    );
}
