import { Link, useForm } from '@inertiajs/react';
import type { PaymentMethod } from '../../types';
import FormSection, { FormField, inputClass, primaryButtonClass, secondaryButtonClass, selectClass } from './FormField';

const BUILTIN = ['stripe', 'bank_transfer', 'cod', 'paddle'];

export default function PaymentMethodForm({ method, onCancel }: { method?: PaymentMethod; onCancel?: () => void }) {
    const isEdit = Boolean(method);
    const isBuiltin = method ? BUILTIN.includes(method.code) : false;
    const form = useForm({
        code: method?.code ?? '',
        title: method?.title ?? '',
        description: method?.description ?? '',
        instructions: method?.instructions ?? '',
        kind: method?.kind ?? 'manual',
        is_enabled: method?.is_enabled ?? false,
        position: method?.position ?? 0,
    });
    function submit(e: React.FormEvent) {
        e.preventDefault();
        if (isEdit && method)
            form.post(`/admin/payments/${method.id}`, {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
        else
            form.post('/admin/payments', {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
    }
    return (
        <form onSubmit={submit} className="max-w-4xl space-y-6">
            <FormSection
                title="Payment method"
                description={
                    isBuiltin
                        ? 'Built-in method: title, instructions, order and enabled state are yours to change; code and kind are fixed.'
                        : 'Custom offline method. Orders placed with it stay pending until you mark them paid.'
                }
            >
                <div className="grid gap-5 sm:grid-cols-2">
                    <FormField label="Title" required error={form.errors.title}>
                        <input
                            value={form.data.title}
                            onChange={(e) => form.setData('title', e.target.value)}
                            className={inputClass}
                            placeholder="Bank transfer"
                        />
                    </FormField>
                    <FormField label="Code" required error={form.errors.code}>
                        <input
                            value={form.data.code}
                            disabled={isBuiltin}
                            onChange={(e) => form.setData('code', e.target.value)}
                            className={inputClass}
                            placeholder="bank_transfer"
                        />
                    </FormField>
                    <FormField label="Kind" required error={form.errors.kind}>
                        <select
                            value={form.data.kind}
                            disabled={isBuiltin}
                            onChange={(e) => form.setData('kind', e.target.value as PaymentMethod['kind'])}
                            className={selectClass}
                        >
                            {isBuiltin ? (
                                <option value={form.data.kind}>{form.data.kind}</option>
                            ) : (
                                <>
                                    <option value="manual">Manual / bank transfer</option>
                                    <option value="cod">Cash on delivery</option>
                                </>
                            )}
                        </select>
                    </FormField>
                    <FormField label="Position" error={form.errors.position}>
                        <input
                            type="number"
                            value={form.data.position}
                            onChange={(e) => form.setData('position', Number(e.target.value))}
                            className={inputClass}
                        />
                    </FormField>
                    <FormField label="Description" error={form.errors.description} className="sm:col-span-2">
                        <input
                            value={form.data.description}
                            onChange={(e) => form.setData('description', e.target.value)}
                            className={inputClass}
                            placeholder="Shown under the title at checkout"
                        />
                    </FormField>
                    <FormField
                        label="Instructions"
                        error={form.errors.instructions}
                        hint="Shown at checkout and on the order confirmation page."
                        className="sm:col-span-2"
                    >
                        <textarea
                            value={form.data.instructions}
                            onChange={(e) => form.setData('instructions', e.target.value)}
                            className={inputClass}
                            rows={3}
                            placeholder="Transfer to IBAN … using your order number as reference."
                        />
                    </FormField>
                    <label className="flex items-center gap-2 text-sm">
                        <input
                            type="checkbox"
                            checked={form.data.is_enabled}
                            onChange={(e) => form.setData('is_enabled', e.target.checked)}
                        />
                        Enabled at checkout
                    </label>
                </div>
                {method?.kind === 'paddle' && (
                    <p className="mt-5 rounded-[2px] bg-paper px-4 py-3 text-xs leading-5 text-[var(--color-muted)]">
                        Paddle checkout in the billing package needs pre-created catalog prices, so it cannot charge
                        arbitrary cart totals yet. This method stays hidden at checkout even when enabled, until that
                        gap is closed in the package.
                    </p>
                )}
                {method?.kind === 'stripe' && (
                    <p className="mt-5 rounded-[2px] bg-paper px-4 py-3 text-xs leading-5 text-[var(--color-muted)]">
                        Card checkout also needs Stripe keys under Configuration → Settings (or the environment).
                        Without keys this method is hidden at checkout even when enabled.
                    </p>
                )}
            </FormSection>
            <div className="flex gap-3">
                <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                    {isEdit ? 'Save method' : 'Create method'}
                </button>
                {onCancel ? (
                    <button type="button" onClick={onCancel} className={secondaryButtonClass}>
                        Cancel
                    </button>
                ) : (
                    <Link href="/admin/payments" className={secondaryButtonClass}>
                        Cancel
                    </Link>
                )}
            </div>
        </form>
    );
}
