import { Link } from '@inertiajs/react';
import LocaleForm from '../../../components/admin/LocaleForm';
import { secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';


export default function Create() {
    return (
        <AdminLayout title="New locale" active="locales">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">New locale</h2>
                <Link href="/admin/locales" className={secondaryButtonClass}>Back</Link>
            </div>
            <LocaleForm />
        </AdminLayout>
    );
}
