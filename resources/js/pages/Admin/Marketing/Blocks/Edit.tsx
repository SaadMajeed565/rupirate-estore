import { MarketingForm } from '../../../../components/admin/MarketingCrud';
import { blocksResource } from '../../../../components/admin/marketingResources';
import type { CmsBlock, MarketingLookups } from '../../../../types';

export default function Edit({ block, lookups }: { block: CmsBlock; lookups: MarketingLookups }) {
    return <MarketingForm resource={blocksResource} record={block} lookups={lookups} />;
}
