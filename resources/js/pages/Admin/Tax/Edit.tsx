import { Link, router } from '@inertiajs/react';
import TaxForm from '../../../components/admin/TaxForm';
import { dangerButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { TaxCategory, TaxRate } from '../../../types';

type Props = { taxCategory: TaxCategory; rates: TaxRate[] };

export default function Edit({ taxCategory, rates }: Props) {
    function destroy() {
        if (!confirm('Delete this tax category?')) return;
        router.delete(`/admin/tax/${taxCategory.id}`);
    }
    return (
        <AdminLayout title={`Edit ${taxCategory.name}`} active="tax">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">Edit tax category</h2>
                <div className="flex gap-2">
                    <Link href="/admin/tax" className={secondaryButtonClass}>Back</Link>
                    <button type="button" onClick={destroy} className={dangerButtonClass}>Delete</button>
                </div>
            </div>
            <TaxForm taxCategory={taxCategory} rates={rates} />
        </AdminLayout>
    );
}
