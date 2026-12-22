import { Link, router } from '@inertiajs/react';
import BrandForm from '../../../components/admin/BrandForm';
import { dangerButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Brand } from '../../../types';

type Props = { brand: Brand; productCount: number };

export default function Edit({ brand, productCount }: Props) {
    function destroy() {
        if (!confirm(`Delete brand "${brand.name}"? Its products keep selling; their brand is cleared.`)) return;
        router.delete(`/admin/brands/${brand.slug}`);
    }
    return (
        <AdminLayout title={`Edit ${brand.name}`} active="brands">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Edit brand</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">{brand.slug}</p>
                </div>
                <div className="flex gap-2">
                    <Link href="/admin/brands" className={secondaryButtonClass}>Back to brands</Link>
                    <button type="button" onClick={destroy} className={dangerButtonClass}>Delete</button>
                </div>
            </div>
            <BrandForm brand={brand} productCount={productCount} />
        </AdminLayout>
    );
}
