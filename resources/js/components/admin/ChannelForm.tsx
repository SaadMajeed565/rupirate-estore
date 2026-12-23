import { Link, useForm } from '@inertiajs/react';
import type { Category, Channel, StoreCurrency, StoreLocale } from '../../types';
import FormSection, { FormField, inputClass, primaryButtonClass, secondaryButtonClass } from './FormField';

type Props = {
    channel?: Channel;
    categories: Category[];
    locales: StoreLocale[];
    currencies: StoreCurrency[];
    onCancel?: () => void;
};

export default function ChannelForm({ channel, categories, locales, currencies, onCancel }: Props) {
    const isEdit = Boolean(channel);
    const form = useForm({
        name: channel?.name ?? '',
        code: channel?.code ?? '',
        hostname: channel?.hostname ?? '',
        default_locale_code: channel?.default_locale_code ?? '',
        default_currency_code: channel?.default_currency_code ?? '',
        root_category_id: channel?.root_category_id ?? ('' as number | ''),
        is_default: channel?.is_default ?? false,
        is_active: channel?.is_active ?? true,
    });
    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.transform((data) => ({
            ...data,
            root_category_id: data.root_category_id === '' ? null : Number(data.root_category_id),
        }));
        if (isEdit && channel)
            form.post(`/admin/channels/${channel.id}`, {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
        else
            form.post('/admin/channels', {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
    }
    return (
        <form onSubmit={submit} className="max-w-4xl space-y-6">
            <FormSection
                title="Channel details"
                description="A channel is a storefront: its own hostname, default language and currency, and catalog visibility."
            >
                <div className="grid gap-5 sm:grid-cols-2">
                    <FormField label="Name" required error={form.errors.name}>
                        <input
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            className={inputClass}
                            placeholder="Pakistan store"
                        />
                    </FormField>
                    <FormField label="Code" required error={form.errors.code}>
                        <input
                            value={form.data.code}
                            onChange={(e) => form.setData('code', e.target.value)}
                            className={inputClass}
                            placeholder="pk"
                        />
                    </FormField>
                    <FormField
                        label="Hostname"
                        error={form.errors.hostname}
                        hint="Visitors on this host get this channel. Leave blank for the default channel."
                    >
                        <input
                            value={form.data.hostname}
                            onChange={(e) => form.setData('hostname', e.target.value)}
                            className={inputClass}
                            placeholder="shop.example.com"
                        />
                    </FormField>
                    <FormField label="Root category" error={form.errors.root_category_id}>
                        <select
                            value={form.data.root_category_id}
                            onChange={(e) =>
                                form.setData('root_category_id', e.target.value === '' ? '' : Number(e.target.value))
                            }
                            className={`${inputClass} bg-surface`}
                        >
                            <option value="">None</option>
                            {categories.map((c) => (
                                <option key={c.id} value={c.id}>
                                    {c.name}
                                </option>
                            ))}
                        </select>
                    </FormField>
                    <FormField label="Default locale" error={form.errors.default_locale_code}>
                        <select
                            value={form.data.default_locale_code}
                            onChange={(e) => form.setData('default_locale_code', e.target.value)}
                            className={`${inputClass} bg-surface`}
                        >
                            <option value="">Store default</option>
                            {locales.map((l) => (
                                <option key={l.code} value={l.code}>
                                    {l.name} ({l.code})
                                </option>
                            ))}
                        </select>
                    </FormField>
                    <FormField label="Default currency" error={form.errors.default_currency_code}>
                        <select
                            value={form.data.default_currency_code}
                            onChange={(e) => form.setData('default_currency_code', e.target.value)}
                            className={`${inputClass} bg-surface`}
                        >
                            <option value="">Base currency</option>
                            {currencies.map((c) => (
                                <option key={c.code} value={c.code}>
                                    {c.name} ({c.code})
                                </option>
                            ))}
                        </select>
                    </FormField>
                    <label className="flex items-center gap-2 text-sm">
                        <input
                            type="checkbox"
                            checked={form.data.is_default}
                            onChange={(e) => form.setData('is_default', e.target.checked)}
                        />{' '}
                        Default channel
                    </label>
                    <label className="flex items-center gap-2 text-sm">
                        <input
                            type="checkbox"
                            checked={form.data.is_active}
                            onChange={(e) => form.setData('is_active', e.target.checked)}
                        />{' '}
                        Active
                    </label>
                </div>
            </FormSection>
            <div className="flex gap-3">
                <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                    {isEdit ? 'Save channel' : 'Create channel'}
                </button>
                {onCancel ? (
                    <button type="button" onClick={onCancel} className={secondaryButtonClass}>
                        Cancel
                    </button>
                ) : (
                    <Link href="/admin/markets?tab=channels" className={secondaryButtonClass}>
                        Cancel
                    </Link>
                )}
            </div>
        </form>
    );
}
