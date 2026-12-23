import { MarketingForm } from '../../../../components/admin/MarketingCrud';
import { rulesResource } from '../../../../components/admin/marketingResources';
import type { MarketingLookups } from '../../../../types';

export default function Create({ lookups }: { lookups: MarketingLookups }) {
    return <MarketingForm resource={rulesResource} lookups={lookups} />;
}
