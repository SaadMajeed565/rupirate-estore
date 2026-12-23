import { useForm } from '@inertiajs/react';
import type { Channel, InventorySource } from '../../types';
import FormSection, { FormField, inputClass, primaryButtonClass } from './FormField';

type Props = {
    source?: InventorySource;
    channels: Channel[];
    channelIds?: number[];
};

export default function InventorySourceForm({ source, channels, channelIds = [] }: Props) {
    const form = useForm({
        name: source?.name ?? '',
        code: source?.code ?? '',
        address: source?.address ?? '',
        country: source?.country ?? '',
        priority: source?.priority ?? 0,
        is_default: source?.is_default ?? false,
        is_active: source?.is_active ?? true,
        channel_ids: channelIds,
    });

    function toggleChannel(id: number, checked: boolean) {
        form.setData(
            'channel_ids',
            checked ? [...form.data.channel_ids, id] : form.data.channel_ids.filter((value) => value !== id),
        );
    }

    function submit(e: React.FormEvent) {
        e.preventDefault();
        if (source) {
            form.post(`/admin/inventory/sources/${source.id}`);
        } else {
            form.post('/admin/inventory/sources');
        }
    }

    return (
        <form onSubmit={submit} className="max-w-3xl space-y-6">
            <FormSection
                title={source ? 'Edit inventory source' : 'New inventory source'}
                description="Warehouses reserve in priority order (lower first). Assign channels to limit which storefronts this source fulfils; unassigned sources fulfil every channel."
            >
                <div className="grid gap-5 sm:grid-cols-2">
                    <FormField label="Name" required error={form.errors.name}>
                        <input
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            className={inputClass}
                            placeholder="Main warehouse"
                        />
                    </FormField>
                    <FormField label="Code" required error={form.errors.code}>
                        <input
                            value={form.data.code}
                            onChange={(e) => form.setData('code', e.target.value)}
                            className={inputClass}
                            placeholder="main"
                        />
                    </FormField>
                    <FormField label="Address" error={form.errors.address} className="sm:col-span-2">
                        <textarea
                            value={form.data.address}
                            onChange={(e) => form.setData('address', e.target.value)}
                            className={`${inputClass} min-h-20 resize-y`}
                        />
                    </FormField>
                    <FormField label="Country (ISO code)" error={form.errors.country}>
                        <input
                            value={form.data.country}
                            maxLength={2}
                            onChange={(e) => form.setData('country', e.target.value.toUpperCase())}
                            className={inputClass}
                            placeholder="PK"
                        />
                    </FormField>
                    <FormField label="Priority" error={form.errors.priority} hint="Lower reserves first.">
                        <input
                            type="number"
                            value={form.data.priority}
                            onChange={(e) => form.setData('priority', Number(e.target.value))}
                            className={inputClass}
                        />
                    </FormField>
                    <label className="flex items-center gap-2 text-sm">
                        <input
                            type="checkbox"
                            checked={form.data.is_default}
                            onChange={(e) => form.setData('is_default', e.target.checked)}
                        />
                        Default source (backorders and form stock land here)
                    </label>
                    <label className="flex items-center gap-2 text-sm">
                        <input
                            type="checkbox"
                            checked={form.data.is_active}
                            onChange={(e) => form.setData('is_active', e.target.checked)}
                        />
                        Active
                    </label>
                    {channels.length > 0 && (
                        <div className="sm:col-span-2">
                            <p className="mb-2 text-sm text-[var(--color-muted)]">Channels served (none = all)</p>
                            <div className="flex flex-wrap gap-4">
                                {channels.map((channel) => (
                                    <label key={channel.id} className="flex items-center gap-2 text-sm">
                                        <input
                                            type="checkbox"
                                            checked={form.data.channel_ids.includes(channel.id)}
                                            onChange={(e) => toggleChannel(channel.id, e.target.checked)}
                                        />
                                        {channel.name}
                                    </label>
                                ))}
                            </div>
                        </div>
                    )}
                </div>
            </FormSection>
            <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                {form.processing ? 'Saving...' : source ? 'Save source' : 'Create source'}
            </button>
        </form>
    );
}
