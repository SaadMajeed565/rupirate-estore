import type { PropsWithChildren, ReactNode } from 'react';

export const inputClass =
    'w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 text-sm text-[var(--color-ink)] transition focus:border-[var(--color-moss)] disabled:opacity-60';

export const selectClass =
    'w-full rounded-[2px] border border-[var(--color-line)] bg-surface px-4 py-2.5 text-sm text-[var(--color-ink)] transition focus:border-[var(--color-moss)]';

/** Filter-bar select: natural width instead of form-field full width. */
export const filterSelectClass = selectClass.replace('w-full', 'w-auto');

export const primaryButtonClass =
    'inline-flex items-center justify-center gap-2 rounded-full bg-[var(--color-moss)] px-5 py-2.5 text-sm font-medium text-white transition hover:bg-[var(--color-moss-dark)] disabled:opacity-60';

export const secondaryButtonClass =
    'inline-flex items-center justify-center gap-2 rounded-full border border-[var(--color-line)] bg-surface px-4 py-2.5 text-sm text-[var(--color-ink)] transition hover:bg-paper';

export const dangerButtonClass =
    'inline-flex items-center justify-center gap-2 rounded-full border border-danger-line bg-surface px-4 py-2.5 text-sm text-danger transition hover:bg-danger-soft';

export const cardClass = 'rounded-[2px] border border-[var(--color-line)] bg-surface';

type FormFieldProps = PropsWithChildren<{
    label: string;
    error?: string;
    hint?: ReactNode;
    required?: boolean;
    className?: string;
}>;

export function FormField({ label, error, hint, required, className = '', children }: FormFieldProps) {
    return (
        <label className={`block text-sm ${className}`}>
            <span className="mb-2 flex items-center gap-1.5 text-[var(--color-muted)]">
                {label}
                {required && <span className="text-danger">*</span>}
            </span>
            {children}
            {hint && <span className="mt-1.5 block text-xs leading-5 text-[var(--color-muted)]">{hint}</span>}
            {error && <span className="mt-1.5 block text-xs text-danger">{error}</span>}
        </label>
    );
}

export default function FormSection({
    title,
    description,
    id,
    children,
}: PropsWithChildren<{ title: string; description?: string; id?: string }>) {
    return (
        <section id={id} className={`${cardClass} scroll-mt-32 p-6 sm:p-7`}>
            <div className="mb-6 border-b border-[var(--color-line)] pb-4">
                <h2 className="font-serif text-2xl tracking-tight">{title}</h2>
                {description && <p className="mt-1 text-sm text-[var(--color-muted)]">{description}</p>}
            </div>
            {children}
        </section>
    );
}
