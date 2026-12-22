import { Link, router } from '@inertiajs/react';
import FamilyForm from '../../../components/admin/FamilyForm';
import { dangerButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { AttributeFamily, CatalogAttribute } from '../../../types';

type Props = { family: AttributeFamily; attributes: CatalogAttribute[]; assignedAttributeIds: number[] };

export default function Edit({ family, attributes, assignedAttributeIds }: Props) {
    function destroy() {
        if (!confirm(`Delete family "${family.name}"? Products keep selling; their family is cleared.`)) return;
        router.delete(`/admin/families/${family.id}`);
    }
    return (
        <AdminLayout title={`Edit ${family.name}`} active="families">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Edit family</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">{family.code}</p>
                </div>
                <div className="flex gap-2">
                    <Link href="/admin/families" className={secondaryButtonClass}>Back to families</Link>
                    <button type="button" onClick={destroy} className={dangerButtonClass}>Delete</button>
                </div>
            </div>
            <FamilyForm family={family} attributes={attributes} assignedAttributeIds={assignedAttributeIds} />
        </AdminLayout>
    );
}
