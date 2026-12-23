import { Link, useForm } from '@inertiajs/react';
import type { StoreLocale } from '../../types';
import FormSection, { FormField, inputClass, primaryButtonClass, secondaryButtonClass } from './FormField';

export default function LocaleForm({ locale, onCancel }: { locale?: StoreLocale; onCancel?: () => void }) {
    const isEdit = Boolean(locale);
    const form = useForm({
        code: locale?.code ?? '',
        name: locale?.name ?? '',
        is_default: locale?.is_default ?? false,
        is_active: locale?.is_active ?? true,
        position: locale?.position ?? 0,
    });
    function submit(e: React.FormEvent) {
        e.preventDefault();
        if (isEdit && locale)
            form.post(`/admin/locales/${locale.id}`, {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
        else
            form.post('/admin/locales', {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
    }
    return (
        <form onSubmit={submit} className="max-w-4xl space-y-6">
            <FormSection
                title="Locale details"
                description="Direction (ltr/rtl) is derived from the locale code. Product and category translations are edited on each product/category."
            >
                <div className="grid gap-5 sm:grid-cols-2">
                    <FormField label="Code" required error={form.errors.code} hint="e.g. en, ur, ar, pt-BR">
                        <input
                            value={form.data.code}
                            onChange={(e) => form.setData('code', e.target.value)}
                            className={inputClass}
                            placeholder="ur"
                        />
                    </FormField>
                    <FormField label="Name" required error={form.errors.name}>
                        <input
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            className={inputClass}
                            placeholder="Urdu"
                        />
                    </FormField>
                    <FormField label="Position" error={form.errors.position}>
                        <input
                            type="number"
                            value={form.data.position}
                            onChange={(e) => form.setData('position', Number(e.target.value))}
                            className={inputClass}
                        />
                    </FormField>
                    <div className="flex items-end gap-6 pb-2">
                        <label className="flex items-center gap-2 text-sm">
                            <input
                                type="checkbox"
                                checked={form.data.is_default}
                                onChange={(e) => form.setData('is_default', e.target.checked)}
                            />{' '}
                            Default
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
                </div>
            </FormSection>
            <div className="flex gap-3">
                <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                    {isEdit ? 'Save locale' : 'Create locale'}
                </button>
                {onCancel ? (
                    <button type="button" onClick={onCancel} className={secondaryButtonClass}>
                        Cancel
                    </button>
                ) : (
                    <Link href="/admin/markets?tab=locales" className={secondaryButtonClass}>
                        Cancel
                    </Link>
                )}
            </div>
        </form>
    );
}
