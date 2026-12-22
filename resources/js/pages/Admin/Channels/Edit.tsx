import { Link, router } from '@inertiajs/react';
import ChannelForm from '../../../components/admin/ChannelForm';
import { dangerButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Category, Channel, StoreCurrency, StoreLocale } from '../../../types';

type Props = { channel: Channel; categories: Category[]; locales: StoreLocale[]; currencies: StoreCurrency[] };

export default function Edit({ channel, categories, locales, currencies }: Props) {
    function destroy() {
        if (!confirm('Delete this channel?')) return;
        router.delete(`/admin/channels/${channel.id}`);
    }
    return (
        <AdminLayout title={`Edit ${channel.name}`} active="channels">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">Edit channel</h2>
                <div className="flex gap-2">
                    <Link href="/admin/channels" className={secondaryButtonClass}>Back</Link>
                    <button type="button" onClick={destroy} className={dangerButtonClass}>Delete</button>
                </div>
            </div>
            <ChannelForm channel={channel} categories={categories} locales={locales} currencies={currencies} />
        </AdminLayout>
    );
}
