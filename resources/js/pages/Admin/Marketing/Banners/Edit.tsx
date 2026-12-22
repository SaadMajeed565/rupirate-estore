import { MarketingForm } from '../../../../components/admin/MarketingCrud';
import { bannersResource } from '../../../../components/admin/marketingResources';
import type { Banner, MarketingLookups } from '../../../../types';

export default function Edit({ banner, lookups }: { banner: Banner; lookups: MarketingLookups }) {
    return <MarketingForm resource={bannersResource} record={banner} lookups={lookups} />;
}
