import { router, useForm, usePage } from '@inertiajs/react';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import FormSection, { FormField, cardClass, inputClass, primaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminTabs from '../../../components/admin/AdminTabs';
import { developersTabs } from '../../../components/admin/hubs';

type Token = {
    id: number;
    name: string;
    abilities: string[];
    last_used_at: string | null;
    expires_at: string | null;
    created_at: string;
};

export default function Tokens({ tokens, abilities }: { tokens: Token[]; abilities: string[] }) {
    const page = usePage<{ apiTokenOnce?: string | null }>();
    const plainToken = page.props.apiTokenOnce;
    const form = useForm({
        name: '',
        abilities: [] as string[],
        expires_in_days: null as number | null,
    });

    function toggle(ability: string, checked: boolean) {
        form.setData(
            'abilities',
            checked ? [...form.data.abilities, ability] : form.data.abilities.filter((a) => a !== ability),
        );
    }

    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.post('/admin/api-tokens', {
            preserveScroll: true,
            onSuccess: () => form.reset(),
        });
    }

    function revoke(token: Token) {
        if (!confirm(`Revoke token "${token.name}"? Clients using it will stop working immediately.`)) return;
        router.delete(`/admin/api-tokens/${token.id}`, { preserveScroll: true });
    }

    return (
        <AdminLayout title="Developers" active="developers">
            <AdminTabs tabs={developersTabs} active="tokens" label="Developers" />
            <div className="mb-6">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">API tokens</h2>
                <p className="mt-1 text-sm text-[var(--color-muted)]">
                    Bearer tokens for the admin REST API, issued to your admin account. A token only grants the
                    abilities you tick, and admin endpoints also require your account to stay an admin.
                </p>
            </div>

            {plainToken && (
                <div className="mb-6 rounded-[2px] border border-success-line bg-success-soft px-5 py-4">
                    <p className="text-sm font-medium text-success">
                        Copy this token now — it will not be shown again.
                    </p>
                    <code className="mt-2 block overflow-x-auto rounded-[2px] bg-surface px-3 py-2 font-mono text-sm break-all">
                        {plainToken}
                    </code>
                </div>
            )}

            <form onSubmit={submit} className="mb-8 max-w-4xl">
                <FormSection
                    title="Issue a token"
                    description="Name it after the client or integration that will use it."
                >
                    <div className="grid gap-5">
                        <div className="grid gap-5 sm:grid-cols-2">
                            <FormField label="Name" required error={form.errors.name}>
                                <input
                                    value={form.data.name}
                                    onChange={(e) => form.setData('name', e.target.value)}
                                    className={inputClass}
                                    placeholder="Warehouse sync"
                                />
                            </FormField>
                            <FormField
                                label="Expires in days"
                                error={form.errors.expires_in_days}
                                hint="Leave blank for no expiry."
                            >
                                <input
                                    type="number"
                                    min={1}
                                    value={form.data.expires_in_days ?? ''}
                                    onChange={(e) =>
                                        form.setData(
                                            'expires_in_days',
                                            e.target.value === '' ? null : Number(e.target.value),
                                        )
                                    }
                                    className={inputClass}
                                    placeholder="90"
                                />
                            </FormField>
                        </div>
                        <FormField label="Abilities" required error={form.errors.abilities}>
                            <div className="grid gap-2 sm:grid-cols-2">
                                {abilities.map((ability) => (
                                    <label
                                        key={ability}
                                        className="flex cursor-pointer items-center gap-3 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 text-sm"
                                    >
                                        <input
                                            type="checkbox"
                                            className="h-4 w-4 accent-[var(--color-moss)]"
                                            checked={form.data.abilities.includes(ability)}
                                            onChange={(e) => toggle(ability, e.target.checked)}
                                        />
                                        <code className="font-mono text-[13px]">{ability}</code>
                                    </label>
                                ))}
                            </div>
                        </FormField>
                        <div>
                            <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                                {form.processing ? 'Issuing...' : 'Issue token'}
                            </button>
                        </div>
                    </div>
                </FormSection>
            </form>

            <div className={`${cardClass} overflow-hidden`}>
                <DataGrid
                    id="admin-api-tokens"
                    rows={tokens}
                    rowId={(token) => token.id}
                    searchText={(token) => `${token.name} ${token.abilities.join(' ')}`}
                    searchPlaceholder="Search tokens..."
                    pageSize={25}
                    emptyTitle="No tokens yet"
                    emptyHint="Issue one above to call the admin API."
                    massActions={[
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'api-tokens.csv',
                                    tokens.filter((token) => ids.includes(token.id)),
                                    [
                                        { label: 'ID', value: (token) => token.id },
                                        { label: 'Token', value: (token) => token.name },
                                        { label: 'Abilities', value: (token) => token.abilities.join(', ') },
                                        { label: 'Created', value: (token) => token.created_at },
                                        { label: 'Last used', value: (token) => token.last_used_at ?? '' },
                                        { label: 'Expires', value: (token) => token.expires_at ?? '' },
                                    ],
                                ),
                        },
                    ]}
                    columns={[
                        {
                            key: 'token',
                            label: 'Token',
                            sortValue: (token) => token.name,
                            render: (token) => (
                                <span className="font-medium">
                                    {token.name}
                                    <span className="block text-xs font-normal text-[var(--color-muted)]">
                                        Created {token.created_at}
                                    </span>
                                </span>
                            ),
                        },
                        {
                            key: 'abilities',
                            label: 'Abilities',
                            hideOnMobile: true,
                            sortValue: (token) => token.abilities.join(', '),
                            render: (token) => (
                                <span className="flex flex-wrap gap-1.5">
                                    {token.abilities.map((ability) => (
                                        <StatusBadge key={ability} tone="slate">
                                            {ability}
                                        </StatusBadge>
                                    ))}
                                </span>
                            ),
                        },
                        {
                            key: 'last-used',
                            label: 'Last used',
                            hideOnMobile: true,
                            sortValue: (token) => token.last_used_at ?? '',
                            render: (token) => (
                                <span className="text-[var(--color-muted)]">{token.last_used_at ?? 'Never'}</span>
                            ),
                        },
                        {
                            key: 'expires',
                            label: 'Expires',
                            hideOnMobile: true,
                            sortValue: (token) => token.expires_at ?? '',
                            render: (token) => (
                                <span className="text-[var(--color-muted)]">{token.expires_at ?? 'No expiry'}</span>
                            ),
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (token) => (
                                <div className="flex justify-end">
                                    <button
                                        type="button"
                                        className="inline-flex items-center justify-center rounded-[2px] border border-danger-line bg-surface px-3 py-2 text-sm font-medium text-danger hover:bg-danger-soft"
                                        onClick={() => revoke(token)}
                                    >
                                        Revoke
                                    </button>
                                </div>
                            ),
                        },
                    ]}
                />
            </div>
        </AdminLayout>
    );
}
