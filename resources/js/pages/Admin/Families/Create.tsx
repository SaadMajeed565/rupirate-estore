import { Link } from '@inertiajs/react';
import FamilyForm from '../../../components/admin/FamilyForm';
import { secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { CatalogAttribute } from '../../../types';

type Props = { attributes: CatalogAttribute[] };

export default function Create({ attributes }: Props) {
    return (
        <AdminLayout title="New family" active="families">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">New family</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">Name the family and assign its attributes.</p>
                </div>
                <Link href="/admin/families" className={secondaryButtonClass}>Back to families</Link>
            </div>
            <FamilyForm attributes={attributes} />
        </AdminLayout>
    );
}
