import { MarketingIndex } from '../../../../components/admin/MarketingCrud';
import { blocksResource } from '../../../../components/admin/marketingResources';
import type { Paginator, CmsBlock } from '../../../../types';

export default function Index({ blocks }: { blocks: Paginator<CmsBlock> }) {
    return <MarketingIndex resource={blocksResource} paginator={blocks} />;
}
