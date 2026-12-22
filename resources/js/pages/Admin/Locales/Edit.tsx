import { Link, router } from '@inertiajs/react';
import LocaleForm from '../../../components/admin/LocaleForm';
import { dangerButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { StoreLocale } from '../../../types';

type Props = { locale: StoreLocale };

export default function Edit({ locale }: Props) {
    function destroy() {
        if (!confirm('Delete this locale?')) return;
        router.delete(`/admin/locales/${locale.id}`);
    }
    return (
        <AdminLayout title={`Edit ${locale.name}`} active="locales">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">Edit locale</h2>
                <div className="flex gap-2">
                    <Link href="/admin/locales" className={secondaryButtonClass}>Back</Link>
                    <button type="button" onClick={destroy} className={dangerButtonClass}>Delete</button>
                </div>
            </div>
            <LocaleForm locale={locale} />
        </AdminLayout>
    );
}
