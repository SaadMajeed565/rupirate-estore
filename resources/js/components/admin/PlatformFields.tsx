import type { Channel, StoreLocale, Translation } from '../../types';
import FormSection, { FormField, inputClass } from './FormField';

type Props = {
    channels: Channel[];
    locales: StoreLocale[];
    channelIds: number[];
    translations: Translation[];
    onChannelIds: (ids: number[]) => void;
    onTranslations: (translations: Translation[]) => void;
};

/** Channel visibility + per-locale name/description, shared by product and category forms. */
export default function PlatformFields({
    channels,
    locales,
    channelIds,
    translations,
    onChannelIds,
    onTranslations,
}: Props) {
    const translatableLocales = locales.filter((locale) => !locale.is_default);
    function translationFor(code: string): Translation {
        return translations.find((t) => t.locale_code === code) ?? { locale_code: code, name: '', description: '' };
    }
    function setTranslation(code: string, patch: Partial<Translation>) {
        const next = translatableLocales.map((locale) => {
            const current = translationFor(locale.code);
            return locale.code === code ? { ...current, ...patch } : current;
        });
        onTranslations(next);
    }
    return (
        <>
            <FormSection
                id="channels"
                title="Channels"
                description="Leave all unchecked to sell in every channel. Check channels to limit visibility to them."
            >
                {channels.length === 0 ? (
                    <p className="text-sm text-[var(--color-muted)]">No channels yet.</p>
                ) : (
                    <div className="flex flex-wrap gap-4">
                        {channels.map((channel) => (
                            <label key={channel.id} className="flex items-center gap-2 text-sm">
                                <input
                                    type="checkbox"
                                    checked={channelIds.includes(channel.id)}
                                    onChange={(e) =>
                                        onChannelIds(
                                            e.target.checked
                                                ? [...channelIds, channel.id]
                                                : channelIds.filter((id) => id !== channel.id),
                                        )
                                    }
                                />
                                {channel.name}
                            </label>
                        ))}
                    </div>
                )}
            </FormSection>
            {translatableLocales.length > 0 && (
                <FormSection
                    id="translations"
                    title="Translations"
                    description="Name and description per locale. Blank fields fall back to the default locale."
                >
                    <div className="space-y-6">
                        {translatableLocales.map((locale) => {
                            const translation = translationFor(locale.code);
                            return (
                                <div key={locale.code} className="grid gap-4 sm:grid-cols-2">
                                    <FormField label={`Name (${locale.name})`}>
                                        <input
                                            value={translation.name ?? ''}
                                            onChange={(e) => setTranslation(locale.code, { name: e.target.value })}
                                            className={inputClass}
                                            dir={locale.direction}
                                        />
                                    </FormField>
                                    <FormField label={`Description (${locale.name})`}>
                                        <textarea
                                            value={translation.description ?? ''}
                                            onChange={(e) =>
                                                setTranslation(locale.code, { description: e.target.value })
                                            }
                                            className={`${inputClass} min-h-20 resize-y`}
                                            dir={locale.direction}
                                        />
                                    </FormField>
                                </div>
                            );
                        })}
                    </div>
                </FormSection>
            )}
        </>
    );
}
