import { Link, router } from '@inertiajs/react';
import AttributeForm from '../../../components/admin/AttributeForm';
import { dangerButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { AttributeOption, CatalogAttribute } from '../../../types';

type Props = { attribute: CatalogAttribute; options: AttributeOption[] };

export default function Edit({ attribute, options }: Props) {
    function destroy() {
        if (!confirm(`Delete attribute "${attribute.name}"? Its options will be removed.`)) return;
        router.delete(`/admin/attributes/${attribute.id}`);
    }
    return (
        <AdminLayout title={`Edit ${attribute.name}`} active="catalog-structure">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Edit attribute</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        {attribute.code} · {attribute.kind}
                    </p>
                </div>
                <div className="flex gap-2">
                    <Link href="/admin/catalog-structure?tab=attributes" className={secondaryButtonClass}>
                        Back to attributes
                    </Link>
                    <button type="button" onClick={destroy} className={dangerButtonClass}>
                        Delete
                    </button>
                </div>
            </div>
            <AttributeForm attribute={attribute} options={options} />
        </AdminLayout>
    );
}
