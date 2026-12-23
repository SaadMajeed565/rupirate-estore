import { Head, router, useForm } from '@inertiajs/react';
import StatusBadge from '../../../components/admin/StatusBadge';
import FormSection, {
    FormField,
    cardClass,
    inputClass,
    primaryButtonClass,
    secondaryButtonClass,
    selectClass,
} from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminTabs from '../../../components/admin/AdminTabs';
import { contentTabs } from '../../../components/admin/hubs';

type Tokens = {
    ink: string;
    muted: string;
    paper: string;
    sand: string;
    line: string;
    moss: string;
    mossDark: string;
    clay: string;
};
type Theme = { code: string; name: string; description: string; headings: string; radius: string; tokens: Tokens };
type Channel = {
    id: number;
    name: string;
    code: string;
    hostname?: string | null;
    theme_code?: string | null;
    is_default?: boolean;
};
type Settings = {
    theme_code: string;
    store_name: string;
    logo_text: string;
    announcement_text: string;
    theme_accent: string;
    theme_ink: string;
    theme_paper: string;
};

function Swatches({ tokens }: { tokens: Tokens }) {
    const entries: [string, string][] = [
        ['Paper', tokens.paper],
        ['Ink', tokens.ink],
        ['Accent', tokens.moss],
        ['Clay', tokens.clay],
        ['Sand', tokens.sand],
    ];
    return (
        <div className="flex flex-wrap gap-2">
            {entries.map(([label, color]) => (
                <span key={label} className="inline-flex items-center gap-1.5 text-xs text-[var(--color-muted)]">
                    <span
                        className="h-4 w-4 rounded-full border border-[var(--color-line)]"
                        style={{ background: color }}
                    />
                    {label} {color}
                </span>
            ))}
        </div>
    );
}

export default function AdminThemes({
    themes,
    channels,
    settings,
}: {
    themes: Theme[];
    channels: Channel[];
    settings: Settings;
}) {
    const form = useForm({
        theme_code: settings.theme_code,
        store_name: settings.store_name,
        logo_text: settings.logo_text || '',
        announcement_text: settings.announcement_text || '',
        theme_accent: settings.theme_accent || '',
        theme_ink: settings.theme_ink || '',
        theme_paper: settings.theme_paper || '',
        channels: channels.map((channel) => ({ channel_id: channel.id, theme_code: channel.theme_code || '' })),
    });

    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.post('/admin/themes', { preserveScroll: true });
    }

    function preview(code: string) {
        router.post('/admin/themes/preview', { theme_code: code });
    }

    return (
        <AdminLayout title="Content & appearance" active="content">
            <AdminTabs tabs={contentTabs} active="themes" label="Content & appearance" />
            <Head title="Storefront themes" />
            <div className="mb-6 flex flex-wrap items-start justify-between gap-3">
                <div>
                    <h2 className="font-serif text-2xl">Storefront themes</h2>
                    <p className="mt-1 max-w-2xl text-sm text-[var(--color-muted)]">
                        Pick the store-wide theme, assign a different one per channel, and layer your own logo text,
                        announcement bar and color tokens on top. Preview is visible only in your admin session.
                    </p>
                </div>
                <button type="button" onClick={() => preview('')} className={secondaryButtonClass}>
                    Clear preview
                </button>
            </div>

            <form onSubmit={submit} className="max-w-5xl space-y-6">
                <div className="grid gap-4 md:grid-cols-2">
                    {themes.map((theme) => {
                        const selected = form.data.theme_code === theme.code;
                        return (
                            <div
                                key={theme.code}
                                className={`${cardClass} p-5 ${selected ? 'outline-2 outline-[var(--color-moss)]' : ''}`}
                                style={{
                                    background: theme.tokens.paper,
                                    color: theme.tokens.ink,
                                    borderRadius: theme.radius,
                                }}
                            >
                                <div className="flex flex-wrap items-center gap-2">
                                    <p
                                        className={
                                            theme.headings === 'serif'
                                                ? 'font-serif text-2xl'
                                                : 'text-2xl font-semibold tracking-tight'
                                        }
                                    >
                                        {theme.name}
                                    </p>
                                    {selected && <StatusBadge tone="moss">Store-wide theme</StatusBadge>}
                                </div>
                                <p className="mt-2 text-sm leading-6" style={{ color: theme.tokens.muted }}>
                                    {theme.description}
                                </p>
                                <div className="mt-4">
                                    <Swatches tokens={theme.tokens} />
                                </div>
                                <p className="mt-3 text-xs" style={{ color: theme.tokens.muted }}>
                                    Headings: {theme.headings} · Corners: {theme.radius}
                                </p>
                                <div className="mt-4 flex flex-wrap gap-2">
                                    <button
                                        type="button"
                                        onClick={() => form.setData('theme_code', theme.code)}
                                        className={selected ? primaryButtonClass : secondaryButtonClass}
                                    >
                                        {selected ? 'Selected' : 'Use store-wide'}
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => preview(theme.code)}
                                        className={secondaryButtonClass}
                                    >
                                        Preview
                                    </button>
                                </div>
                            </div>
                        );
                    })}
                </div>
                {form.errors.theme_code && <p className="text-sm text-danger">{form.errors.theme_code}</p>}

                <FormSection
                    title="Customization"
                    description="Applied over whichever theme a channel resolves to. Leave a color blank to keep the theme token."
                >
                    <div className="grid gap-5 sm:grid-cols-2">
                        <FormField label="Store name" required error={form.errors.store_name}>
                            <input
                                value={form.data.store_name}
                                onChange={(e) => form.setData('store_name', e.target.value)}
                                className={inputClass}
                            />
                        </FormField>
                        <FormField
                            label="Logo text"
                            hint="Shown in the header instead of the store name."
                            error={form.errors.logo_text}
                        >
                            <input
                                value={form.data.logo_text}
                                onChange={(e) => form.setData('logo_text', e.target.value)}
                                className={inputClass}
                                placeholder="Rupirate"
                            />
                        </FormField>
                        <div className="sm:col-span-2">
                            <FormField
                                label="Announcement bar"
                                hint="Replaces the free-shipping line at the very top. Blank keeps the default."
                                error={form.errors.announcement_text}
                            >
                                <input
                                    value={form.data.announcement_text}
                                    onChange={(e) => form.setData('announcement_text', e.target.value)}
                                    className={inputClass}
                                    placeholder="Eid sale — up to 30% off this week"
                                />
                            </FormField>
                        </div>
                        <FormField label="Accent color" hint="Hex like #1f6f5c." error={form.errors.theme_accent}>
                            <div className="flex items-center gap-2">
                                <input
                                    type="color"
                                    aria-label="Accent color picker"
                                    value={
                                        /^#[0-9a-fA-F]{6}$/.test(form.data.theme_accent)
                                            ? form.data.theme_accent
                                            : '#1f6f5c'
                                    }
                                    onChange={(e) => form.setData('theme_accent', e.target.value)}
                                    className="h-10 w-12 shrink-0 rounded-[2px] border border-[var(--color-line)] bg-surface p-1"
                                />
                                <input
                                    value={form.data.theme_accent}
                                    onChange={(e) => form.setData('theme_accent', e.target.value)}
                                    className={inputClass}
                                    placeholder="Theme default"
                                />
                            </div>
                        </FormField>
                        <FormField label="Ink color" hint="Hex like #1c1a17." error={form.errors.theme_ink}>
                            <input
                                value={form.data.theme_ink}
                                onChange={(e) => form.setData('theme_ink', e.target.value)}
                                className={inputClass}
                                placeholder="Theme default"
                            />
                        </FormField>
                        <FormField label="Paper color" hint="Hex like #faf8f4." error={form.errors.theme_paper}>
                            <input
                                value={form.data.theme_paper}
                                onChange={(e) => form.setData('theme_paper', e.target.value)}
                                className={inputClass}
                                placeholder="Theme default"
                            />
                        </FormField>
                    </div>
                </FormSection>

                <FormSection
                    title="Per-channel themes"
                    description="A channel theme wins over the store-wide theme for visitors on that channel's hostname."
                >
                    <div className="grid gap-4">
                        {channels.map((channel, index) => (
                            <div
                                key={channel.id}
                                className="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--color-line)] pt-4 first:border-t-0 first:pt-0"
                            >
                                <div>
                                    <p className="font-medium">
                                        {channel.name}{' '}
                                        {channel.is_default && <StatusBadge tone="slate">Default channel</StatusBadge>}
                                    </p>
                                    <p className="mt-0.5 text-xs text-[var(--color-muted)]">
                                        {channel.code}
                                        {channel.hostname ? ` · ${channel.hostname}` : ''}
                                    </p>
                                </div>
                                <select
                                    aria-label={`Theme for ${channel.name}`}
                                    value={form.data.channels[index]?.theme_code || ''}
                                    onChange={(e) => {
                                        const next = form.data.channels.map((row, i) =>
                                            i === index ? { ...row, theme_code: e.target.value } : row,
                                        );
                                        form.setData('channels', next);
                                    }}
                                    className={`${selectClass} w-auto`}
                                >
                                    <option value="">Inherit store-wide</option>
                                    {themes.map((theme) => (
                                        <option key={theme.code} value={theme.code}>
                                            {theme.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                        ))}
                        {channels.length === 0 && <p className="text-sm text-[var(--color-muted)]">No channels yet.</p>}
                    </div>
                </FormSection>

                <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                    Save theme settings
                </button>
            </form>
        </AdminLayout>
    );
}
