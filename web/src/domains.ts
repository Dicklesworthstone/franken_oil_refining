/** The capability map: what the library covers, which crates and unit models do it, and where to see it on the page. */
export interface Domain {
  name: string;
  icon: string;
  hue: string;
  crates?: string[];
  /** Modules of forl-unitops. */
  units?: string[];
  /** The test files of forl-unitops that cover it, separated by spaces. Each file belongs to one entry. */
  tests?: string;
  parts: string[];
  /** One thing about it that is unusual, and true of the code. */
  fact: string;
  /** The section that shows it. */
  to: string;
  see: string;
}
export const domains: Domain[] = [
  { name: "Crude and assays", icon: "flask", hue: "#ffc94d", crates: ["assay", "basis", "stream"], tests: "assay_cargo assay_slate slate crude_slate_dispatch bd_112_response", parts: ["Boiling curves", "Cutpoints", "Metals", "Viscosity blending"], fact: "A lab assay becomes 5-degree slices with seven elements counted in each one.", to: "barrel", see: "Distill a barrel" },
  { name: "Distillation", icon: "tower", hue: "#ffab5e", units: ["desalter", "cdu", "column", "draw", "pumparound", "vacuum", "wash", "fug", "kremser", "gas_plant", "separation", "thermal_flash"], tests: "assay_distillation assay_fired_distillation bd_058_c0_chain bd_112_cdu bd_112_column bd_112_desalter bd_112_draw bd_112_gas_material bd_112_gas_numerics bd_112_material_flash bd_112_ph_flash bd_112_preheat bd_112_pumparound bd_112_thermal_flash bd_112_vdu network_cdu network_gas_absorber network_gas_plant network_stripping plant_crude_blend plant_crude_cuts plant_crude_second plant_crude_state plant_crude_tower plant_crude_width plant_refinery_year plant_vacuum_tower", parts: ["Desalter", "Crude tower", "Pumparounds", "Vacuum tower", "Gas plant", "Flash drums"], fact: "Fenske, Underwood, Gilliland and Kremser do the sizing, on streams that add up exactly.", to: "barrel", see: "Move a cutpoint" },
  { name: "Conversion", icon: "bolt", hue: "#ff9466", units: ["fcc", "coker", "reformer", "l0"], tests: "bd_113_fcc bd_115_reformer bd_116_coker coker_cycle coker_parcel l0_conversion network_fcc network_reformer reformer plant_coker plant_cracker plant_cracker_follows plant_cracker_gas plant_cracker_runs plant_cracker_second plant_hydrocracker_runs plant_reformer", parts: ["Catalytic cracker", "Delayed coker", "Reformer"], fact: "The cracker and its regenerator share one heat balance, so the coke made is the coke burned.", to: "coke", see: "Run the coke drums" },
  { name: "Treating", icon: "filter", hue: "#ff7f86", units: ["hydrotreater", "hydrodenitrogenation", "amine", "amine_regenerator", "sws"], tests: "amine_regenerator bd_114 bd_117_amine bd_117_sws hdn network_amine network_hdn network_hydrotreater plant_amine plant_hydrotreater plant_sour_water", parts: ["Sulfur removal", "Nitrogen removal", "Amine", "Sour water"], fact: "Sulfur and nitrogen removal compete for the same hydrogen, bed by bed.", to: "map", see: "Open the operating map" },
  { name: "Hydrogen", icon: "loop", hue: "#ff6d96", units: ["smr", "psa", "hydrogen_header"], tests: "hydrogen_header network_psa network_smr plant_furnace plant_hydrogen_stack plant_smr psa smr", parts: ["Steam reforming", "Pressure swing", "Shared header"], fact: "Every consumer draws on one header, in an order you set.", to: "refinery", see: "Squeeze the hydrogen" },
  { name: "Sulfur and air", icon: "wind", hue: "#ef74b8", crates: ["emissions"], units: ["sru", "tgtu", "oxidation"], tests: "claus_air network_sulfur oxidation sru tgtu", parts: ["Claus plant", "Tail gas", "Stack emissions"], fact: "Emissions are counted at the last outlet, from what actually leaves it.", to: "sulfur", see: "Follow the sulfur" },
  { name: "Heat and utilities", icon: "flame", hue: "#d97fe2", crates: ["thermo-bridge"], units: ["heater", "fouling", "combustion", "fuel_gas", "cooling_water", "wastewater"], tests: "bd_112_fouling bd_112_heater combustion cooling_water effluent fuel_gas network_cooling_water network_fired_boiler network_fired_heater network_thermal network_utilities network_wastewater plant_crude_heater plant_detroit_five plant_detroit_heaters plant_refinery_fires slow_state steam_header wastewater water_treatment_train", parts: ["Fired heaters", "Fuel gas", "Cooling water", "Fouling", "Wastewater"], fact: "Cooling follows the weather, and exchangers foul as they run.", to: "flow", see: "Open a unit’s books" },
  { name: "Tanks and movements", icon: "tank", hue: "#bd8bff", crates: ["tankage"], tests: "tank_dispatch", parts: ["Receipts", "Transfers", "Certified blends", "Shipments"], fact: "A transfer happens completely or not at all.", to: "hold", see: "Hold oil in a tank" },
  { name: "Whole flowsheets", icon: "swap", hue: "#9a96ff", crates: ["flowsheet", "balance"], tests: "bd_119_network", parts: ["Recycle loops", "Campaigns", "Supplies"], fact: "A recycle loop has to close to the last micromole and joule before you see an answer.", to: "flow", see: "Trace the plant" },
  { name: "Plans with proofs", icon: "chart", hue: "#7aa8ff", crates: ["plan", "opt"], parts: ["Crude slates", "Pooling", "Bids", "Value of information"], fact: "A separate checker verifies each best plan, in fractions that never round.", to: "pool", see: "Beat a false peak" },
  { name: "Worlds and agents", icon: "crew", hue: "#5cc3f0", crates: ["world", "clock", "observe", "gym-contract", "warrant"], parts: ["Seats", "Late readings", "Deadlines", "Authority"], fact: "Each seat sees what its gauges have reported so far, and nothing else.", to: "session", see: "Ride along with an agent" },
  { name: "Evidence and records", icon: "seal", hue: "#47dcc6", crates: ["claim", "store", "src", "ingest", "registry", "signer", "runtime", "types", "qty", "wire"], tests: "citations plant_figures", parts: ["Journal", "Fingerprints", "Data rights", "Forecasts"], fact: "Records are only ever added, and each one carries a fingerprint of its contents.", to: "board", see: "Read the forecasts" },
];
