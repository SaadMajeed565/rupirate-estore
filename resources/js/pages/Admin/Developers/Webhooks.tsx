import { router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';
import StatusBadge from '../../../components/admin/StatusBadge';
import FormSection, {
    FormField,
    cardClass,
    inputClass,
    primaryButtonClass,
    secondaryButtonClass,
} from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';

type Endpoint = {
    id: number;
    name: string;
    url: string;
    events: string[];
    is_active: boolean;
    created_at: string;
    updated_at: string;
};

type Delivery = {
    id: number;
    webhook_endpoint_id: number;
    endpoint_name: string | null;
    delivery_id: string;
    event: string;
    status: string;
    attempts: number;
    response_status: number | null;
    error: string | null;
    last_attempt_at: string | null;
    created_at: string;
};

export default function Webhooks({
    endpoints,
    deliveries,
    events,
}: {
    endpoints: Endpoint[];
    deliveries: Delivery[];
    events: string[];
}) {
    const page = usePage<{ webhookSecretOnce?: string | null }>();
    const generatedSecret = page.props.webhookSecretOnce;
    const [editing, setEditing] = useState<Endpoint | null>(null);
    const form = useForm({
        name: '',
        url: '',
        secret: '',
        events: [] as string[],
        is_active: true,
    });

    function startEdit(endpoint: Endpoint) {
        setEditing(endpoint);
        form.setData({
            name: endpoint.name,
            url: endpoint.url,
            secret: '',
            events: endpoint.events,
            is_active: endpoint.is_active,
        });
        window.scrollTo({ top: 0, behavior: 'smooth' });
    }

    function cancelEdit() {
        setEditing(null);
        form.reset();
        form.setData('is_active', true);
    }

    function toggle(event: string, checked: boolean) {
        form.setData(
            'events',
            checked ? [...form.data.events, event] : form.data.events.filter((e) => e !== event),
        );
    }

    function submit(e: React.FormEvent) {
        e.preventDefault();
        const url = editing ? `/admin/webhooks/${editing.id}` : '/admin/webhooks';
        form.post(url, {
            preserveScroll: true,
            onSuccess: () => cancelEdit(),
        });
    }

    function destroy(endpoint: Endpoint) {
        if (!confirm(`Delete webhook endpoint "${endpoint.name}"? Its delivery log goes with it.`)) return;
        router.delete(`/admin/webhooks/${endpoint.id}`, { preserveScroll: true });
    }

    function test(endpoint: Endpoint) {
        router.post(`/admin/webhooks/${endpoint.id}/test`, {}, { preserveScroll: true });
    }

    return (
        <AdminLayout title="Webhooks" active="webhooks">
            <div className="mb-6">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">Webhook endpoints</h2>
                <p className="mt-1 text-sm text-[var(--color-muted)]">
                    Signed event deliveries to your systems. Each attempt is HMAC-SHA256 signed with the endpoint
                    secret; failed deliveries retry with backoff. Destinations must be public HTTPS unless the
                    server is configured otherwise.
                </p>
            </div>

            {generatedSecret && (
                <div className="mb-6 rounded-[2px] border border-[#d7e8e2] bg-[#eef7f4] px-5 py-4">
                    <p className="text-sm font-medium text-[#1f5f4f]">
                        Signing secret for the new endpoint — copy it now, it will not be shown again.
                    </p>
                    <code className="mt-2 block overflow-x-auto rounded-[2px] bg-white px-3 py-2 font-mono text-sm break-all">
                        {generatedSecret}
                    </code>
                </div>
            )}

            <form onSubmit={submit} className="mb-8 max-w-4xl">
                <FormSection
                    title={editing ? `Edit ${editing.name}` : 'New endpoint'}
                    description="Choose the events this endpoint receives. Leave the secret blank to generate one (or keep the current one when editing)."
                >
                    <div className="grid gap-5">
                        <div className="grid gap-5 sm:grid-cols-2">
                            <FormField label="Name" required error={form.errors.name}>
                                <input
                                    value={form.data.name}
                                    onChange={(e) => form.setData('name', e.target.value)}
                                    className={inputClass}
                                    placeholder="ERP sync"
                                />
                            </FormField>
                            <FormField label="URL" required error={form.errors.url}>
                                <input
                                    value={form.data.url}
                                    onChange={(e) => form.setData('url', e.target.value)}
                                    className={inputClass}
                                    placeholder="https://example.com/hooks/store"
                                />
                            </FormField>
                        </div>
                        <FormField
                            label="Signing secret"
                            error={form.errors.secret}
                            hint="At least 16 characters. Blank generates one and shows it once."
                        >
                            <input
                                value={form.data.secret}
                                onChange={(e) => form.setData('secret', e.target.value)}
                                className={inputClass}
                                placeholder={editing ? 'Leave blank to keep current secret' : 'Leave blank to generate'}
                                autoComplete="off"
                            />
                        </FormField>
                        <FormField label="Events" required error={form.errors.events}>
                            <div className="grid gap-2 sm:grid-cols-2">
                                {events.map((event) => (
                                    <label
                                        key={event}
                                        className="flex cursor-pointer items-center gap-3 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 text-sm"
                                    >
                                        <input
                                            type="checkbox"
                                            className="h-4 w-4 accent-[var(--color-moss)]"
                                            checked={form.data.events.includes(event)}
                                            onChange={(e) => toggle(event, e.target.checked)}
                                        />
                                        <code className="font-mono text-[13px]">{event}</code>
                                    </label>
                                ))}
                            </div>
                        </FormField>
                        <label className="flex cursor-pointer items-start gap-3 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 text-sm">
                            <input
                                type="checkbox"
                                className="mt-0.5 h-4 w-4 accent-[var(--color-moss)]"
                                checked={form.data.is_active}
                                onChange={(e) => form.setData('is_active', e.target.checked)}
                            />
                            <span>
                                <span className="block font-medium">Active</span>
                                <span className="mt-0.5 block text-xs text-[var(--color-muted)]">
                                    Inactive endpoints receive nothing; queued deliveries to them fail.
                                </span>
                            </span>
                        </label>
                        <div className="flex gap-3">
                            <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                                {form.processing ? 'Saving...' : editing ? 'Save changes' : 'Create endpoint'}
                            </button>
                            {editing && (
                                <button type="button" onClick={cancelEdit} className={secondaryButtonClass}>
                                    Cancel
                                </button>
                            )}
                        </div>
                    </div>
                </FormSection>
            </form>

            <div className={`${cardClass} mb-8 overflow-hidden`}>
                <div className="overflow-x-auto">
                    <table className="w-full min-w-[820px] text-left text-sm">
                        <thead className="bg-[#faf8f4] text-xs tracking-wide text-[var(--color-muted)] uppercase">
                            <tr>
                                <th className="px-5 py-3 font-medium">Endpoint</th>
                                <th className="px-5 py-3 font-medium">Events</th>
                                <th className="px-5 py-3 font-medium">Status</th>
                                <th className="px-5 py-3 text-right font-medium">Actions</th>
                            </tr>
                        </thead>
                        <tbody>
                            {endpoints.map((endpoint) => (
                                <tr key={endpoint.id} className="border-t border-[var(--color-line)] hover:bg-[#fbfaf7]">
                                    <td className="px-5 py-4 font-medium">
                                        {endpoint.name}
                                        <span className="block max-w-[320px] truncate text-xs font-normal text-[var(--color-muted)]">
                                            {endpoint.url}
                                        </span>
                                    </td>
                                    <td className="px-5 py-4">
                                        <span className="flex flex-wrap gap-1.5">
                                            {endpoint.events.map((event) => (
                                                <StatusBadge key={event} tone="slate">
                                                    {event}
                                                </StatusBadge>
                                            ))}
                                        </span>
                                    </td>
                                    <td className="px-5 py-4">
                                        <StatusBadge tone={endpoint.is_active ? 'moss' : 'slate'}>
                                            {endpoint.is_active ? 'Active' : 'Inactive'}
                                        </StatusBadge>
                                    </td>
                                    <td className="px-5 py-4">
                                        <div className="flex justify-end gap-2">
                                            <button type="button" className={secondaryButtonClass} onClick={() => test(endpoint)}>
                                                Test ping
                                            </button>
                                            <button type="button" className={secondaryButtonClass} onClick={() => startEdit(endpoint)}>
                                                Edit
                                            </button>
                                            <button
                                                type="button"
                                                className="inline-flex items-center justify-center rounded-[2px] border border-[#e5c9c2] bg-white px-3 py-2 text-sm font-medium text-[#b45443] hover:bg-[#fff7f5]"
                                                onClick={() => destroy(endpoint)}
                                            >
                                                Delete
                                            </button>
                                        </div>
                                    </td>
                                </tr>
                            ))}
                            {endpoints.length === 0 && (
                                <tr className="border-t border-[var(--color-line)]">
                                    <td colSpan={4} className="px-5 py-8 text-center text-[var(--color-muted)]">
                                        No endpoints yet. Create one above to receive store events.
                                    </td>
                                </tr>
                            )}
                        </tbody>
                    </table>
                </div>
            </div>

            <h3 className="mb-3 font-serif text-xl text-[var(--color-ink)]">Recent deliveries</h3>
            <div className={`${cardClass} overflow-hidden`}>
                <div className="overflow-x-auto">
                    <table className="w-full min-w-[820px] text-left text-sm">
                        <thead className="bg-[#faf8f4] text-xs tracking-wide text-[var(--color-muted)] uppercase">
                            <tr>
                                <th className="px-5 py-3 font-medium">Event</th>
                                <th className="px-5 py-3 font-medium">Endpoint</th>
                                <th className="px-5 py-3 font-medium">Status</th>
                                <th className="px-5 py-3 font-medium">Attempts</th>
                                <th className="px-5 py-3 font-medium">Response</th>
                                <th className="px-5 py-3 font-medium">When</th>
                            </tr>
                        </thead>
                        <tbody>
                            {deliveries.map((delivery) => (
                                <tr key={delivery.id} className="border-t border-[var(--color-line)] hover:bg-[#fbfaf7]">
                                    <td className="px-5 py-4">
                                        <code className="font-mono text-[13px]">{delivery.event}</code>
                                        <span className="block text-xs text-[var(--color-muted)]">{delivery.delivery_id}</span>
                                    </td>
                                    <td className="px-5 py-4">{delivery.endpoint_name ?? '—'}</td>
                                    <td className="px-5 py-4">
                                        <StatusBadge
                                            tone={
                                                delivery.status === 'delivered'
                                                    ? 'moss'
                                                    : delivery.status === 'failed'
                                                      ? 'clay'
                                                      : 'slate'
                                            }
                                        >
                                            {delivery.status}
                                        </StatusBadge>
                                        {delivery.error && (
                                            <span className="mt-1 block max-w-[280px] text-xs text-[var(--color-muted)]">
                                                {delivery.error}
                                            </span>
                                        )}
                                    </td>
                                    <td className="px-5 py-4">{delivery.attempts}</td>
                                    <td className="px-5 py-4">{delivery.response_status ?? '—'}</td>
                                    <td className="px-5 py-4 text-[var(--color-muted)]">
                                        {delivery.last_attempt_at ?? delivery.created_at}
                                    </td>
                                </tr>
                            ))}
                            {deliveries.length === 0 && (
                                <tr className="border-t border-[var(--color-line)]">
                                    <td colSpan={6} className="px-5 py-8 text-center text-[var(--color-muted)]">
                                        No deliveries yet.
                                    </td>
                                </tr>
                            )}
                        </tbody>
                    </table>
                </div>
            </div>
        </AdminLayout>
    );
}
