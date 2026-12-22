import { Head } from '@inertiajs/react';
import StoreLayout from '../../layouts/StoreLayout';

export default function PageShow({ page }: { page: { title: string; lead: string; body: string } }) {
    return (
        <StoreLayout>
            <Head title={page.title} />
            <div className="mx-auto max-w-4xl px-5 py-16 sm:px-8">
                <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">Store</p>
                <h1 className="mt-4 font-serif text-5xl tracking-tight">{page.title}</h1>
                <p className="mt-5 text-lg leading-8 text-[var(--color-muted)]">{page.lead}</p>
                <div className="mt-8 rounded-[2px] border border-[var(--color-line)] bg-surface p-8 text-sm leading-8 text-[var(--color-muted)]">
                    {page.body}
                </div>
            </div>
        </StoreLayout>
    );
}
