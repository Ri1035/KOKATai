// Extra ECharts series/components, loaded on demand by Chart.vue.
// The overview's screen-time line chart only needs the base line/grid/markArea modules; keeping the
// other chart types in this async chunk keeps bar/pie/radar/scatter/heatmap/custom code out of the
// first render. Calling use() more than once is harmless.
import * as echarts from "echarts/core";
import { BarChart, PieChart, ScatterChart, HeatmapChart, RadarChart, CustomChart } from "echarts/charts";
import {
  TooltipComponent, LegendComponent, RadarComponent, CalendarComponent, VisualMapComponent,
  MarkLineComponent, MarkPointComponent,
} from "echarts/components";

echarts.use([
  BarChart, PieChart, ScatterChart, HeatmapChart, RadarChart, CustomChart, TooltipComponent, LegendComponent,
  RadarComponent, CalendarComponent, VisualMapComponent, MarkLineComponent, MarkPointComponent,
]);
