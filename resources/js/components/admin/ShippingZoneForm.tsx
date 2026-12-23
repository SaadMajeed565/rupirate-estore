import { Link, useForm } from '@inertiajs/react';
import type { ShippingZone, ShippingZoneRegion } from '../../types';
import FormSection, { FormField, inputClass, primaryButtonClass, secondaryButtonClass } from './FormField';

type RegionRow = { country: string; state: string; postcode_from: string; postcode_to: string };
const emptyRegion: RegionRow = { country: '', state: '', postcode_from: '', postcode_to: '' };

export default function ShippingZoneForm({
    zone,
    regions = [],
    onCancel,
}: {
    zone?: ShippingZone;
    regions?: ShippingZoneRegion[];
    onCancel?: () => void;
}) {
    const isEdit = Boolean(zone);
    const form = useForm({
        name: zone?.name ?? '',
        code: zone?.code ?? '',
        is_active: zone?.is_active ?? true,
        position: zone?.position ?? 0,
        regions: (regions.length
            ? regions.map((r) => ({
                  country: r.country ?? '',
                  state: r.state ?? '',
                  postcode_from: r.postcode_from ?? '',
                  postcode_to: r.postcode_to ?? '',
              }))
            : [emptyRegion]) as RegionRow[],
    });
    function setRegion(index: number, patch: Partial<RegionRow>) {
        form.setData(
            'regions',
            form.data.regions.map((r, i) => (i === index ? { ...r, ...patch } : r)),
        );
    }
    function submit(e: React.FormEvent) {
        e.preventDefault();
        if (isEdit && zone)
            form.post(`/admin/shipping-zones/${zone.id}`, {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
        else
            form.post('/admin/shipping-zones', {
                preserveScroll: true,
                preserveState: Boolean(onCancel),
                onSuccess: () => onCancel?.(),
            });
    }
    return (
        <form onSubmit={submit} className="max-w-4xl space-y-6">
            <FormSection
                title="Shipping zone"
                description="A destination belongs to this zone when any region below matches it. Shipping methods can be limited to a zone."
            >
                <div className="grid gap-5 sm:grid-cols-2">
                    <FormField label="Name" required error={form.errors.name}>
                        <input
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            className={inputClass}
                            placeholder="Domestic"
                        />
                    </FormField>
                    <FormField label="Code" required error={form.errors.code}>
                        <input
                            value={form.data.code}
                            onChange={(e) => form.setData('code', e.target.value)}
                            className={inputClass}
                            placeholder="domestic"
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
                    <label className="flex items-end gap-2 pb-2 text-sm">
                        <input
                            type="checkbox"
                            checked={form.data.is_active}
                            onChange={(e) => form.setData('is_active', e.target.checked)}
                        />
                        Active
                    </label>
                </div>
            </FormSection>
            <FormSection
                title="Regions"
                description="Blank fields match anything. Postcode ranges are inclusive; blank rows are dropped. A zone with no regions matches nowhere."
            >
                <div className="space-y-4">
                    {form.data.regions.map((region, index) => (
                        <div key={index} className="grid gap-3 sm:grid-cols-[110px_1fr_140px_140px_auto]">
                            <input
                                value={region.country}
                                onChange={(e) => setRegion(index, { country: e.target.value.toUpperCase() })}
                                className={inputClass}
                                placeholder="Country"
                                aria-label="Country"
                            />
                            <input
                                value={region.state}
                                onChange={(e) => setRegion(index, { state: e.target.value })}
                                className={inputClass}
                                placeholder="State / region"
                                aria-label="State"
                            />
                            <input
                                value={region.postcode_from}
                                onChange={(e) => setRegion(index, { postcode_from: e.target.value })}
                                className={inputClass}
                                placeholder="Postcode from"
                                aria-label="Postcode from"
                            />
                            <input
                                value={region.postcode_to}
                                onChange={(e) => setRegion(index, { postcode_to: e.target.value })}
                                className={inputClass}
                                placeholder="Postcode to"
                                aria-label="Postcode to"
                            />
                            <button
                                type="button"
                                className={secondaryButtonClass}
                                onClick={() =>
                                    form.setData(
                                        'regions',
                                        form.data.regions.filter((_, i) => i !== index),
                                    )
                                }
                            >
                                Remove
                            </button>
                        </div>
                    ))}
                    <button
                        type="button"
                        className={secondaryButtonClass}
                        onClick={() => form.setData('regions', [...form.data.regions, emptyRegion])}
                    >
                        Add region
                    </button>
                </div>
            </FormSection>
            <div className="flex gap-3">
                <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                    {isEdit ? 'Save zone' : 'Create zone'}
                </button>
                {onCancel ? (
                    <button type="button" onClick={onCancel} className={secondaryButtonClass}>
                        Cancel
                    </button>
                ) : (
                    <Link href="/admin/shipping?tab=zones" className={secondaryButtonClass}>
                        Cancel
                    </Link>
                )}
            </div>
        </form>
    );
}
