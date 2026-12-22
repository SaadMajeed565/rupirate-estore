import { Link, router } from '@inertiajs/react';
import CurrencyForm from '../../../components/admin/CurrencyForm';
import { dangerButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { StoreCurrency } from '../../../types';

type Props = { currency: StoreCurrency };

export default function Edit({ currency }: Props) {
    function destroy() {
        if (!confirm('Delete this currency?')) return;
        router.delete(`/admin/currencies/${currency.id}`);
    }
    return (
        <AdminLayout title={`Edit ${currency.code}`} active="currencies">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">Edit currency</h2>
                <div className="flex gap-2">
                    <Link href="/admin/currencies" className={secondaryButtonClass}>Back</Link>
                    <button type="button" onClick={destroy} className={dangerButtonClass}>Delete</button>
                </div>
            </div>
            <CurrencyForm currency={currency} />
        </AdminLayout>
    );
}
