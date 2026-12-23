import { MarketingForm } from '../../../../components/admin/MarketingCrud';
import { bannersResource } from '../../../../components/admin/marketingResources';
import type { MarketingLookups } from '../../../../types';

export default function Create({ lookups }: { lookups: MarketingLookups }) {
    return <MarketingForm resource={bannersResource} lookups={lookups} />;
}
