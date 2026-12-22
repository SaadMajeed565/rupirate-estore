import { MarketingForm } from '../../../../components/admin/MarketingCrud';
import { rulesResource } from '../../../../components/admin/marketingResources';
import type { PriceRule, MarketingLookups } from '../../../../types';

export default function Edit({ rule, lookups }: { rule: PriceRule; lookups: MarketingLookups }) {
    return <MarketingForm resource={rulesResource} record={rule} lookups={lookups} />;
}
