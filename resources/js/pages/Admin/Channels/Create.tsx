import { Link } from '@inertiajs/react';
import ChannelForm from '../../../components/admin/ChannelForm';
import { secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Category, StoreCurrency, StoreLocale } from '../../../types';

type Props = { categories: Category[]; locales: StoreLocale[]; currencies: StoreCurrency[] };

export default function Create({ categories, locales, currencies }: Props) {
    return (
        <AdminLayout title="New channel" active="channels">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">New channel</h2>
                <Link href="/admin/channels" className={secondaryButtonClass}>Back</Link>
            </div>
            <ChannelForm categories={categories} locales={locales} currencies={currencies} />
        </AdminLayout>
    );
}
