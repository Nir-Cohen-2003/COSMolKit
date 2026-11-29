# MS-Ready SMILES implementation reference

*Chemical rules and a toolkit independent implementation specification*

Research date 8 October 2026   |   Reference version 1.0

An MS-Ready SMILES is a serialization of a standardized molecular component used for mass-spectrometric database searching and substance linking. It is not a special SMILES syntax. The central implementation decision is to return zero, one, or several component structures per input substance, retain their provenance, and apply a documented chemical normalization policy.

Use a molecular graph, not string replacement. Salt separation, proton changes, tautomer transformations, stereochemistry handling, and aromaticity all require graph operations. A canonical SMILES writer only serializes the graph; it does not perform these chemical decisions.

For a new implementation, choose one target explicitly: reproduce a pinned historical workflow; implement the published EPA concept with your own tested rules; or build a single-parent preprocessing method for a particular dataset. Only the first can claim release-level equivalence after conformance testing. A largest-fragment method is a separate policy.

### How to read this reference

Published policy refers to McEachran et al. 2018 and EPA documentation [1, 2]. Release inspection refers to the downloadable MS-ready v2.5.8 workflow published in February 2022 [3]. Engineering recommendation identifies a proposed deterministic implementation choice. These evidence levels are deliberately kept separate.

The companion archive contains the original 2018 exclusion SDF, the 32-row exclusion table extracted from v2.5.8, connected reaction definitions in their original MRV format, workflow XML settings, and the release sample inputs and outputs. It also contains the 2024 QSAR rule supplement, clearly labeled as a different profile [4, 5].

### The most consequential requirements

- Keep every eligible component and link it to the input substance. An organic counterion may be an analyte in its own right.
- Neutralize only through defined, chemically valid transformations. Permanent ions and charge-separated functional groups can remain charged.
- Pin the transformation rules, their order, matching semantics, hydrogen policy, aromaticity model, identity key and serialization engine.
- Keep the original structure and an audit trail. The MS-Ready structure is a derived search representation, not a replacement for the substance record.

## 1 Published workflow and profile boundaries

The 2018 workflow uses KNIME, primarily Indigo chemistry nodes. Its reported sequence is validation; removal of inorganics and separation of mixtures; exclusion-list removal; tautomer and mesomer normalization; neutralization and stereo removal; hydrogen and aromaticity processing; and InChIKey deduplication. It retains multiple eligible components and covalent organometallics. Its exclusion list has 32 entries, compared with 189 for the associated QSAR workflow. Benzoate, fumarate and citrate illustrate secondary components retained for MS searching. Original substances and derived structures remain linked [1].

| Operation | Published MS-Ready intent | Implementation consequence |
| --- | --- | --- |
| Input validation | Check encoding, valence and structural integrity | Return a failure record with the original input. |
| Components | Separate eligible mixture constituents | Use a list of products, not a single optional product. |
| Exclusions | Use the small MS-specific list | Do not import a broad drug salt/solvent list unchanged. |
| Normalization | Choose consistent group and tautomer forms | Use explicit, ordered graph rewrites. |
| Charge | Neutralize where supported | Do not set every formal charge to zero. |
| Stereo | Remove stereochemical information | Clear graph stereo and prevent its reintroduction. |
| Identity | Deduplicate and preserve mappings | Store unique structures separately from source links. |

### What the name does not specify

The term alone does not fix a tautomer engine, isotope policy, metal-disconnection coverage, treatment of stable radicals, exact canonical SMILES bytes, or handling of every unsupported structure. Therefore, store the profile name and version with every output. The 2024 QSAR publication provides more implementation detail, but a QSAR exclusion list or organometallic filter must not silently become an MS-Ready rule [4].

EPA currently documents formula and monoisotopic-mass searches against desalted, separated MS-Ready structures and points to the 2018 method [2]. That documentation establishes the intended search behavior; it does not establish that today’s production database uses the downloaded v2.5.8 binary unchanged.

## 2 Evidence from the downloadable workflow

### Version and inspection scope

The GitHub releases API returned v2.5.8 as the newest listed release on the research date. Its release notes identify KNIME 4.5 and Indigo 2.0. The inspected asset is MS-ready_2.5.8-knime_4.5.knwf. The companion archive records its SHA-256 digest and preserves its XML configuration. Inspection was static, supplemented by reading the bundled sample files; the complete KNIME workflow was not executed [3].

### A stereochemistry discrepancy that matters for a port

Feature Remover node 180 selects Chirality, Cis-trans and Isotopes, alongside Pseudoatoms, Highlighting and Data S-groups. It appends a column named ColumnValues (feature remover). The subsequent transformations select ColumnValues. Feature Remover node 322 also appends a separate column; downstream rename node 3437 renames ColumnValues to Mol Block. Thus a removed-feature column is not automatically the graph subsequently processed.

The supplied summary CSV contains 654 data rows. No output SMILES contains @, but 63 contain / or \\. The geraniol row, 106-24-1_1, contains CC(C)=CCC/C(/C)=C/CO and an InChI with /b10-7+. These are observations of the supplied sample, not proof of every runtime path. The column routing is a plausible explanation, requiring a full reference run to confirm. An implementation of the published stereo-free policy should assert absence of both atom and bond stereo after serialization [3].

### Isotopes and pseudoatoms

Isotope removal is selected in node 180, but this configuration alone does not prove effective isotope removal through the complete path. Treat isotope behavior as a conformance question. If labeled spectra or internal standards matter, preserve an isotope-aware structure and mass separately even when the search identity removes isotopes.

The feature-removal implementation removes pseudoatoms as atoms [6]. For a new chemically conservative profile, reject unresolved wildcard or Markush inputs rather than delete a placeholder and accidentally create a definite molecule. That is a deliberate deviation from blind feature removal.

### Normalization is conditional

Within Tauto_Neut, metanode 3418 separates rows by total net charge: nonzero-charge rows enter subsequent neutralization batches; zero-charge rows bypass those batches. Nitro normalization occurs before and after this region. Consequently, a net-zero zwitterion is not necessarily rewritten into an uncharged depiction by the saved workflow. Keep this distinction in conformance tests [3].

## 3 Molecular graph requirements and validation

Engineering recommendation. The core interface should accept a parsed molecular graph and return a result containing products, exclusions, warnings and transformation events. A plain function returning one SMILES string cannot faithfully represent the component policy.

### Minimum graph data

- Atom: element or atomic number, isotope mass number, formal charge, radical state, explicit hydrogen count, implicit hydrogen policy, aromatic flag and stable input atom identifier.
- Bond: endpoints, bond order, aromatic status, stereo/direction, and supported coordination or dative information.
- Molecule: connected components, molecule-level stereo annotations, atom maps, query or polymer metadata, and original record identifier.

Keep explicit hydrogen atoms distinct from bracket hydrogen counts and inferred hydrogens. For example, [NH3+] contains a charged N atom with three attached hydrogens; it is not the same graph as an uncharged N until a proton-removal transformation is applied. [Na+] and [Na] also encode different charge and hydrogen assumptions.

### Validation sequence

1. Validate record boundaries and SMILES syntax. Reject empty inputs, reaction SMILES supplied as a molecule, unmatched brackets/rings, unknown elements and disconnected malformed fragments. Keep line numbers and record IDs.

2. Parse with a documented permissiveness level. Some nonstandard functional-group depictions need a permissive graph reader before a repair rule can act. A parser that rejects every hypervalent nitrogen depiction immediately will not reproduce a workflow that repairs selected nitro representations.

3. Reject unresolved queries, wildcards, variable repeat counts and unspecified attachment points unless you have a separate expansion procedure. A known finite oligomer is different from an unspecified polymer.

4. Apply only recognized representation repairs, then recompute atom properties and validate valence. If valence remains unsupported, emit INVALID_VALENCE or UNSUPPORTED_CHEMISTRY rather than guessing a bond order or replacing the molecule.

5. Validate again after each transformation batch and before output. Preserve atom correspondence and log every edit. Successful InChI generation is not a substitute for graph validation [7].

### Filtering scope

A practical small-molecule profile can require at least one carbon atom per retained component and optionally use an element allowlist. The saved workflow includes carbon-presence queries. Do not conflate carbon presence with the exclusion list: carbon dioxide, carbonate, carbon monoxide and methyl iodide need explicit policies. Additional mass/size filters are application constraints, not universal MS-Ready requirements.

## 4 Component separation and exclusion matching

### Return every retained component

Engineering recommendation. First perform the chosen bond-disconnection rules, then compute graph-connected components. Process each component independently. Preserve its source record, original component index, multiplicity and atom correspondence. Remove an eligible component only through a documented filter or exact exclusion match.

For a salt containing a protonated drug and benzoate, both can survive the MS-specific exclusion policy and become two products after normalization. For a mixture containing two neutral organic molecules, return both. For repeated copies of the same molecule, deduplicate the product structure while retaining component multiplicity in the source mapping.

The largest component may be a useful convenience view, but it discards information. If you need one parent for downstream modeling, derive it in an additional step and record a tie-break policy, for example carbon presence, heavy-atom count, mass and canonical graph key. Do not call that selection equivalent to the all-component MS-Ready mapping.

### Match whole components

Exclusion matching should compare a complete component against an exclusion definition. Substructure matching would remove chloride atoms bonded within a drug, phosphate groups in phospholipids, or sulfate functionality in an analyte. Formula equality alone would also equate unrelated constitutional isomers. The v2.5.8 exclusion matcher is configured as exact; its source table is preserved for inspection [3].

Engineering recommendation. Maintain two graphs: the retained analysis graph, and a temporary comparison graph normalized by a small, fixed comparison policy. For the comparison graph, remove stereo and atom maps, reconcile aromatic/Kekule form and apply documented charge/H equivalence for the exclusion entries. Do not allow a broad tautomer or hydrogen repair to change the retained component merely to decide whether it is excluded.

Examples of explicit exclusion equivalence classes are water/hydroxide, ammonia/ammonium and halide/hydrogen-halide forms. These classes must be represented by exact whole-graph patterns or enumerated variants. A one-atom Cl component may match a chloride policy; CCl does not. Treat isotope-labeled exclusions according to the isotope policy.

### Context and empty results

Decide whether exclusions apply only in multi-component input or also to a standalone substance. To approximate the historical search profile, applying the same explicit exclusion policy to all components is defensible; preserve an EXCLUDED_COMPONENT record either way. If every component is excluded, return NO_ELIGIBLE_COMPONENT, not a fabricated “last remaining” fragment.

Recompute components if a later rule splits a graph. Re-run only the documented component filters and keep the new relationship to the original atom IDs. Do not let a library’s default fragment-parent function silently make this decision.

## 5 The exclusion list as implementation data

The following 32 entries are transcribed from the v2.5.8 Table Creator node 2202. SMILES are the table’s stored structures, not newly canonicalized representations. The original 2018 SDF is included separately; its atom valence/H settings must be inspected when reproducing it [3, 8].

| ID | Stored structure | Name |
| --- | --- | --- |
| 23 | `[Bi]` | Bismuth |
| 58 | `P(F)(F)(F)(F)(F)(F)` | Hexafluorophosphate |
| 173 | `CI` | METHYL IODIDE |
| 18 | `[Ba]` | Barium |
| 65 | `I` | Iodide |
| 97 | `[Ag]` | Silver |
| 90 | `O=P(O)(O)O` | Phosphate |
| 100 | `O=S(=O)(O)O` | Sulfate |
| 98 | `[Sr]` | Strontium |
| 2 | `F[B-](F)(F)F` | Tetrafluoroboranuide |
| 24 | `Br` | Bromide |
| 83 | `ON(=O)O` | Nitrate Uncharged |
| 60 | `O=PO` | Hypophosphite Uncharged |
| 145 | `[Zn]` | Zinc |
| 29 | `O=C(O)O` | Carbonate |
| 155 | `O=C(O)O` | Carbonic acid |
| 180 | `[K]O` | Potassium Hydroxide |
| 77 | `[Mg+]O` | Mg Monohydroxide (Looks Odd But Ok In Drug) |
| 182 | `[Na]O` | Sodium Hydroxide |
| 27 | `[Ca]` | Calcium |
| 67 | `[K]` | Potassium |
| 30 | `Cl` | Chloride |
| 133 | `OO` | U_Peroxide |
| 102 | `[S-2]` | Sulphide |
| 14 | `[Al]` | Aluminium |
| 181 | `[Li]O` | Lithium Hydroxide |
| 78 | `[Mg]` | Magnesium |
| 80 | `[Na]` | Sodium |
| 49 | `F` | Fluoride |
| 143 | `O` | Water Or Hydroxide |
| 15 | `N` | Ammonia Or Ammonium |
| 70 | `[Li]` | Lithium |

The duplicate carbonate/carbonic-acid entries are retained as source data. The presence of methyl iodide illustrates why an implementation must import the actual list rather than infer “all inorganic salts.” The list does not include a blanket rule excluding every organic counterion.

## 6 Metal disconnection and organometallics

### Published intent and actual historical coverage

Preserving a covalent organometallic analyte requires a bond-specific policy. The downloaded component-separation metanode has four connected reaction definitions. Three sever a bond to K, Li or Na; the fourth rewrites an iodine-associated sulfur depiction. Their original MRV definitions are in the companion archive [3].

| Rule illustration | Graph effect | Porting issue |
| --- | --- | --- |
| `R-K -> R + K+` | Remove the K bond and produce a separate metal component | Determine ligand charge/H from the original query and engine semantics. |
| `R-Li -> R + Li+` | Analogous lithium disconnection | The attachment pattern is broad, not an N/O-only rule. |
| `R-Na -> R + Na+` | Analogous sodium disconnection | A bonded alkali-metal representation and an ionic dot representation must converge in tests. |
| `R-S(=R)-I -> R-S-R + I-` | Remove iodine and alter a sulfur bond representation | This is a specific representation rewrite, not a general metal-disconnection operation. |

R here denotes an attachment in the source reaction drawing, not a literal atom and not a validated SMIRKS wildcard. The illustrations omit source query details and are not directly executable. The release does not provide a universal “disconnect every metal from everything” rule at this location. Its broad alkali attachment patterns also mean that an absolute promise to preserve every metal-carbon bond would overstate this release’s rule set.

### Engineering recommendation for a broader profile

Separate covalent analyte bonds from ionic/coordination representations. Preserve supported C-Hg, C-Sn and analogous analyte bonds; normalize ionic alkali-metal salts by a separately specified set of disconnection rules. For coordination bonds, define supported metals, ligand donor atoms, bond types, formal-charge redistribution and hydrogen recalculation. Unsupported complexes should be flagged rather than destroyed.

Removing a metal bond is not enough. A carboxylate oxygen, an amine donor and a carbon-metal ligand have different electron and hydrogen consequences. For an ionic sodium carboxylate representation, ligand deprotonation and sodium positive charge must be accounted for before optional ligand neutralization. Validate charge conservation for the disconnection step separately from later proton changes.

Do not use a Standard InChI round trip as a general metal standardizer. Standard InChI omits reconnected metal bonds, and reconstructing its graph can lose covalent organometallic connectivity [7]. If your project excludes organometallics, make that an explicit domain restriction.

## 7 Charges neutralization and hydrogen bookkeeping

### Proton changes rather than charge deletion

Engineering recommendation. Charge normalization requires a local rule, an allowed hydrogen change and a valid product valence. Keep both input and product formula/charge so you can verify what changed.

| Input depiction | Typical target | Required edit |
| --- | --- | --- |
| `CC[NH3+]` | CCN | Remove one N-bound proton; set N charge +1 -> 0. |
| `CC(=O)[O-]` | CC(=O)O | Add one O-bound proton; set O charge -1 -> 0. |
| `[NH3+]CC(=O)[O-]` | NCC(=O)O in a neutral-depiction profile | Transfer proton equivalents between sites; total formula remains unchanged. |
| `C[N+](C)(C)C` | Same permanent cation | No N-H proton exists to remove; preserve +1. |
| `C[N+](=O)[O-]` | Same charge-separated nitro group | Internal formal charges are required by the chosen valence representation. |

These targets are explicit examples for a proposed policy, not a claim that each one was executed through the historical release. In particular, its net-charge gate can bypass neutralization of a zwitterion. A molecule with total charge zero may still contain charged atoms, as both glycine and a nitro compound illustrate [3].

### Permanent and structurally necessary charge

Preserve tetra-substituted ammonium, quaternized aromatic nitrogen without a removable proton, and other onium centers unless a validated, explicitly adopted representation rule applies. Do not remove a substituent, add an implausible hydrogen or invent a radical solely to force zero net charge. Conversely, a protonated tertiary amine has an N-H proton and can legitimately become its neutral amine form.

The historical inventory contains more than acid/base uncharging: radical-to-closed-shell repairs and unusual S, P, B and Si valence/charge transformations are present. A new conservative profile can leave stable radicals and permanent onium chemistry unchanged or flag them. Reproducing those historical rewrites requires reviewing the exact source query and product, not substituting a generic uncharger [3].

### Formula and mass checks

Removing a proton reduces H count by one and charge by one. Adding a proton increases both by one. A prototropic tautomer or internal proton transfer ordinarily preserves elemental/isotopic formula and total charge. Mesomer normalization should preserve composition and total charge; it can redistribute local formal charge and bond order.

Recompute implicit H after graph edits using the selected valence model. Do not retain stale implicit-H caches. A product with valid syntax but a different unintended formula is a failed transformation, even if a canonical SMILES writer accepts it.

## 8 Tautomers mesomers and reaction rules

### Separate the two kinds of normalization

A mesomer/resonance normalization changes bond and charge depiction without moving a proton between constitutional positions. A prototropic tautomer normalization moves H and changes bond order. Neither is the same operation as assigning a canonical atom traversal. The published examples include nitro, azide, keto-enol, enamine-imine and ynol-ketene conversions [9].

For example, C=C(O)C and CC(=O)C can be mapped to a chosen keto form while preserving C3H6O. A valid nitro product retains N+ and O-. For an azide, choose one permitted charge-separated bond pattern and ensure all supported input mesomers converge. A local enol-looking fragment in an aromatic system needs constraints so that a broad keto rule does not incorrectly change aromatic chemistry.

### Ordered rewrites or canonical enumeration

For historical compatibility, port the ordered directed transformations and their guards. For a new profile, a tautomer enumerator plus deterministic selection is possible, but it defines a different normalization algorithm. Enumeration requires a transformation scope, exploration limits and a canonical selection rule; it does not guarantee a experimentally predominant tautomer [10].

A deterministic new selector might prefer defined aromatic and carbonyl patterns, then use an invariant canonical graph key to break ties. Every score and tie-break must be versioned. If enumeration hits its limit, return a limit flag rather than silently claiming full canonical convergence. Atom numbering must not affect the answer.

### What was extracted

The companion inventory contains 111 connected normalization definition appearances, including the same five-entry nitro table at the beginning and end, plus four pre-component disconnection definitions. This is a static inventory count, not 111 unique tautomer rules. Some reactions repair radicals, charges or valence instead. Disconnected example nodes are not promoted into the connected inventory; all configuration files remain available for inspection [3].

Original reaction drawings use R-group labels and may include explicit H, formal charge, radical state, special valence and query bonds. Some molecule-based preview conversions fail on query bonds. Preview reaction SMILES in the JSON are labeled NOT EXECUTABLE and can lose query semantics; MRV and original settings are the source of truth. Do not turn every displayed [*] into an independent wildcard without preserving attachment correspondence.

### The newer QSAR supplement

The 2024 supplement supplies reaction-format rules useful for understanding and porting this family of normalizers. It is included under qsar_rules_2024_original_NOT_msready.txt [5]. Its exact rule selection and ordering must not be represented as the v2.5.8 MS-Ready inventory. Select one baseline and document every adaptation.

## 9 Stereo isotopes aromaticity and SMILES output

### Stereochemistry

Engineering recommendation for the published stereo-free search policy. Clear tetrahedral, double-bond, allene/cumulene and supported enhanced or axial stereo annotations. Clear bond directions and molecule-level stereo groups, and prevent coordinates from causing stereo to be perceived again during serialization. Recompute identifiers only after this operation.

The motivation is a broader search identity, not a physical law that all stereoisomers produce identical data. Mass/formula alone does not distinguish stereoisomers, while chromatography and some MS experiments can distinguish them. Keep the original stereospecific structure as a separate field.

### Isotopic composition

Define whether the search product preserves isotope mass numbers. For ordinary unlabeled compounds, omission of an isotope annotation does not mean “mass number zero”: it means the standard unspecified isotope representation. For [13C], D or T labels, stripping annotations changes isotope identity and exact mass. It may also erase isotope-induced stereo.

For an isotope-blind identity, reset isotope attributes and re-evaluate H counts, then clear any stereo affected by isotope removal. For isotope-aware matching, preserve isotope-labeled H atoms during hydrogen folding and tautomer processing. Maintain a separate isotope-aware analyte graph for labeled spectral data. The saved removal selection is insufficient evidence for universal historical behavior; test both isotopic atoms and isotopic hydrogens [3, 7].

### Hydrogens and aromaticity

Fold ordinary explicit H atoms when useful for pattern matching, then unfold or recompute them as the selected rules require. Bracket H counts, aromatic [nH], hydrides and isotope-labeled H need separate handling. Final ordinary SMILES can use implicit H even if intermediate structures contain explicit H atoms.

Choose and pin an aromaticity model. The release exports Kekule-form structures, while the published workflow also describes aromatization [3]. Aromatic and Kekule SMILES can encode the same intended molecule, but arbitrary alternating bonds cannot be assumed aromatic. Dearomatization or aromatization failures are explicit errors.

### Canonical serialization

Remove atom-map numbers and unrelated drawing metadata for a search product, while retaining an external atom map for provenance. Write one SMILES per retained connected component using fixed writer options. Canonical SMILES are toolkit-specific: compare graph identity or agreed identifiers across toolkits, not string bytes. If isotope labels are preserved, do not use an output option that suppresses both isotopes and stereo merely to eliminate stereo.

## 10 Identity InChI and mass calculation

### Use identifiers after chemical normalization

Generate a Standard InChI and full InChIKey from the final graph when supported. In the historical mapping workflow, these keys are used for duplicate handling [1]. Keep the normalization profile and InChI library version beside them. An optional exact graph key can distinguish final depictions that an identifier intentionally collapses.

Standard InChI handles selected mobile-H relationships, but does not collapse every keto-enol or long-range tautomer relationship. The EPA CASMI analysis reports failures arising from incomplete tautomer collapse [11]. Thus InChI alone cannot replace the explicit transformation scope. As a direct check with Indigo 1.46, acetone CC(=O)C and its enol C=C(O)C generated different Standard InChIKeys; these are diagnostic values from a separate engine, not historical MS-Ready outputs.

```text
CC(=O)C  -> CSCPPACGZOOCGX-UHFFFAOYSA-N
C=C(O)C  -> NARVIWMVBMUEOG-UHFFFAOYSA-N
```

Do not use only the first 14 characters as an all-purpose identity. That deliberately loses some distinctions and does not solve salts, mixture splitting or unsupported tautomer classes. Compute the full key from the final product; use any broader grouping key only as a separate, explicitly defined view.

### Avoid round trip normalization

SMILES -> Standard InChI -> SMILES does not implement exclusion-list removal, all-component retention or the chosen tautomer rules. Reconstruction may omit exact mobile-H positions and metal bonds. AuxInfo can preserve additional input detail, but that does not turn InChI into the MS-Ready rule engine [7].

### Mass is derived from the product and ion hypothesis

Engineering recommendation. Store the final elemental formula, isotope composition, formal charge and neutral-atom formula mass separately. For a genuinely neutral molecule, a protonated ion uses neutral monoisotopic mass plus proton mass; a deprotonated ion uses minus proton mass. A permanently charged cation is not automatically an [M+H]+ precursor. Its ionic mass requires electron-mass correction relative to a sum of neutral-atom isotope masses.

Implement ion/adduct calculation as a separate function with explicit atom changes, charge and mass convention. For charge z, use the appropriate ionic mass divided by |z|. Do not add Na, H, Cl or solvent to the standardized database structure just to imitate an instrument adduct.

Recalculate mass from each product, not from the full original salt or hydrate. Excluding a counterion changes formula and mass; removing stereo changes neither. Stripping an isotope label can change mass. Retain original and derived values for validation.

## 11 A deterministic implementation contract

The following is proposed architecture, not an executable reimplementation of the historical KNIME workflow. Named functions are required capabilities that your chosen toolkit must supply or that you must implement.

```python
def make_msready(record, profile):
    result = Result(record_id=record.id, original=record.smiles)
    graph = parse_validate_and_repair(record.smiles, profile)
    graph = disconnect_selected_bonds(graph, profile.disconnect)
    for index, part in enumerate(connected_components(graph)):
        origin = component_origin(record, part, index)
        reason = component_exclusion_reason(part, profile)
        if reason:
            result.exclude(origin, reason)
            continue
        product = normalize_groups_and_tautomers(clone(part), profile)
        product = normalize_charge_with_guards(product, profile)
        product = apply_isotope_policy(product, profile.isotopes)
        product = clear_selected_stereo(product, profile.stereo)
        product = finalize_H_and_aromaticity(product, profile)
        validate_product_and_edit_invariants(part, product)
        for final in finalize_components(product, profile):
            result.add_product(identify(final, profile), final, origin)
    result.merge_identical_products_keep_all_origin_links()
    return result.with_status_and_profile(profile)
```

In a release-reproduction profile, substitute the actual graph routing, net-charge gate, column choices, failure routes and order for these conceptual functions. Do not add global fixed-point iterations, new rewrites or isotope/stereo changes without marking a deviation.

### Suggested persisted output fields

| Entity | Fields |
| --- | --- |
| Input | record_id, original_smiles, source/version, input formula and charge, parse status |
| Product | product_id, canonical_smiles, InChI, full InChIKey, formula, isotope composition, formal charge, mass convention |
| Mapping | record_id, product_id, component_index, multiplicity, retained original atom IDs |
| Event | stage, rule_id, edited atom/bond IDs, old/new charge/H/formula, warnings |
| Run | profile version, toolkit/version, rule and exclusion hashes, InChI version, canonical writer options |

## 12 Porting the rule engine

### Convert definitions into explicit graph edits

For each rule, record a match graph, query constraints, an atom correspondence, atom changes, bond changes, preconditions and allowed invariants. Unmatched substituents must remain attached to the same mapped atoms. A product should never drop an entire substituent because the reaction drawing uses a schematic R-group.

A mapped example for a selected carboxylate-protonation rule is [C:1](=[O:2])[O-:3] -> [C:1](=[O:2])[OH:3]. This is an illustrative query, not the complete historical rule. Match the carbon’s other bonds unchanged, set oxygen 3 charge to zero, add one hydrogen, and recompute valence. Explicit H handling and product template behavior differ between reaction engines.

Similarly, an illustrative local ketone-enol rewrite can change a C=C bond to C-C, change C-OH to C=O, and move H from O to the adjacent C. Preserve formula and total charge. Define alpha-H availability, aromaticity exclusions and overlapping-match behavior. Do not implement this by replacing substrings such as =C(O).

### Ordering and iteration

The inspected Indigo KNIME transformation source builds a list in reaction-table row order and calls indigo.transform once for each listed reaction [12]. That establishes node-level sequencing in the inspected current source. It does not establish all internal matching or repeat semantics of the original Indigo 2.0 binary.

For a new rule engine, explicitly specify whether a rule affects one match, all matches found before editing, or successive matches until none remain. After an edit, earlier match objects may be invalid. Use stable atom IDs and re-match when necessary. Prevent cycles with a transformation limit and visited graph identities; record any limit hit.

An ordered one-pass rewrite can create a pattern for an earlier rule. A global repeat-until-stable engine can therefore differ from the historical workflow. Test repeated motifs, adjacent motifs, aromatic systems and transformations that expose another charge site.

### Engine capabilities to verify

- Exact whole-graph and subgraph matching with charge, H count, valence, bond order, aromaticity and radical constraints.
- Atom-mapped edits with deterministic handling of symmetry and preservation of unmatched atoms.
- Consistent hydrogen inference and valence validation after every bond/charge change.
- Canonical labeling and serialization independent of input atom order.
- Explicit control of stereo perception, isotope removal, metal coordination and query bonds.

If your toolkit lacks one of these capabilities, implement the missing operation or narrow the supported domain and return an explicit unsupported status. A port should not silently downgrade a query bond, radical constraint or exact exclusion into an unconstrained wildcard.

## 13 Worked SMILES cases for implementation

These are engineering acceptance cases for a declared published-concept profile. Output strings are representative chemically interpretable SMILES, not promised canonical bytes or observed historical outputs. “Same” means unchanged relevant chemistry after normalization.

| Input | Expected products or policy | What this checks |
| --- | --- | --- |
| `CC[NH3+].[Cl-]` | CCN | Desalt; remove one amine proton. |
| `CC(=O)[O-].[Na+]` | CC(=O)O | Remove metal component; restore acid H. |
| `CC(=O)O[Na]` | CC(=O)O | Bonded and ionic sodium forms converge. |
| `C[N+](C)(C)C.[Cl-]` | C[N+](C)(C)C | Permanent nitrogen charge survives. |
| `CC[NH3+].O=C([O-])c1ccccc1` | CCN and O=C(O)c1ccccc1 | Retain organic counterion as a second analyte. |
| `CCO.CN` | CCO and CN | Keep both eligible mixture components. |
| `CCO.O` | CCO | Remove water if the profile excludes it. |
| `CCO.CCO` | One CCO identity, multiplicity 2 | Deduplicate while preserving source count. |
| `[Na+].[Cl-]` | No eligible product | Do not return the “largest” inorganic fragment. |
| `CCl` | Same CCl | Excluding chloride does not delete covalent Cl. |

## Worked SMILES cases continued

Continuation of the engineering acceptance cases in Section 13. These targets implement a declared profile; they are not a historical reference run.

| Input | Expected products or policy | What this checks |
| --- | --- | --- |
| `COP(=O)(O)O` | Same connected analyte | Excluding phosphate does not delete a phosphate group. |
| `[NH3+]CC(=O)[O-]` | NCC(=O)O if neutral-depiction policy; otherwise declared zwitterion | Total net zero is not uncharged; historical gate differs. |
| `C[N+](=O)[O-]` | Same nitro charge pattern | Preserve valence-required charge separation. |
| `CC(=O)C and C=C(O)C` | Same chosen keto product | Tautomer scope beyond a canonical writer. |
| `C[C@H](O)C(=O)O` | CC(O)C(=O)O | Remove tetrahedral stereo. |
| `C/C=C/C and C/C=C\C` | Same CC=CC stereo-free identity | Remove E/Z information. |
| `C[13CH2]O` | CCO only in isotope-blind mode; labeled product otherwise | Do not silently change isotope identity. |
| `C[Hg+].[Cl-]` | Retain C[Hg+] in a supported organometallic profile | Do not turn methylmercury into an unrelated hydrocarbon. |
| `*CCO` | Reject unresolved structure in the conservative profile | Do not invent a molecule by deleting a wildcard. |
| `[CH3]` | Retain/flag stable radical in conservative mode; historical repair separately tested | Radical policy is independent of proton neutralization. |

Organic-counterion and water cases depend on the imported list and context policy. Do not use these engineering targets to override a historical reference result without recording the profile difference.

## 14 Verification and conformance tests

### Core invariants

- Idempotence: applying the profile to each final product again returns the same product identity and representation policy.
- Input-order invariance: equivalent SMILES traversals and permutations of component order return the same product identity set.
- Component accounting: every input atom belongs to a retained origin, an exclusion, or an explicitly logged rewrite/deletion.
- Formula accounting: pure tautomer/resonance edits preserve composition and net charge; proton edits change H and charge as specified.
- No unwanted stereo: a stereo-free result has no graph stereo and does not regain it during canonical writing or InChI generation.
- Declared isotope behavior: labeled C, D/T and isotope-induced stereo follow the profile without silent mass changes.
- No hidden single-parent behavior: two eligible components yield two identities; repeat counts and all source mappings survive deduplication.

### Reference comparison

Use the release sample inputs and outputs as a first fixture set. Prefer the SDF or SMILES output for identity validation: the sample summary CSV contains InChI strings with commas missing from layer content, so do not assume that field is an authoritative lossless identifier serialization. Preserve the supplied file unchanged and verify identifiers independently.

Run a pinned full KNIME installation on the same inputs, record all input parameters and compare the native output graph, key, rejected records and source mapping. Then run a stress set: protonated/deprotonated pairs; organic counterions; multi-component co-crystals; repeated components; covalent metals; radicals; nitro/azide alternatives; labeled isotopes; both stereochemistry classes; parser repairs; and aromaticity failures.

Separate discrepancies into parsing, disconnection, exclusions, normalization, charge gate, stereo/isotope handling, identifiers and serialization. Matching a formula is not sufficient: constitutional isomers share formulas. Matching an InChIKey may also conceal a difference in metal bonding or tautomer depiction. Inspect final graphs and the declared identity policy.

### Certification boundary

A useful validation statement is “implements profile X, ruleset hash Y, with these documented domain restrictions.” Claiming “identical to EPA MS-Ready” requires defining the EPA dataset/release and demonstrating equivalence on an appropriate conformance set. A few examples or similar aggregate counts are insufficient.

The archive provides extraction and source material for a port, not a completed execution engine. The preview conversion used current Indigo only to aid reading; query-preserving reaction import and historical engine semantics still need verification in the chosen implementation.

## 15 A recommended starting profile

Engineering recommendation. For a new toolkit-independent implementation, start with all-component retention, the pinned MS-specific exclusion list, explicit local charge/H rules, supported tautomer/group rewrites, stereo-free search identity and preserved original structures. Treat metals, radicals and isotope labels as declared policies. Add broader chemistry only through versioned rules and tests.

```yaml
profile_id: project_msready_v1
basis: published_msready_concept_2018
input: definite_finite_molecular_graph
products: all_eligible_connected_components
exclusions: msready_v2_5_8_table_2202
exclusion_match: exact_graph_with_documented_charge_H_variants
all_excluded: no_product_with_reason
metal_policy: selected_bonds_only_preserve_supported_analytes
charge_policy: local_proton_edits_preserve_permanent_N_cations
zwitterion_policy: explicitly_declared
radical_policy: retain_or_flag_unless_validated_repair
normalization: explicit_ordered_versioned_rules
stereo: remove_atom_and_bond_stereo_from_search_product
isotopes: explicitly_declared_preserve_for_spectral_mass_view
identity: full_standard_inchikey_plus_optional_exact_graph_key
serialization: pinned_toolkit_and_writer_options
provenance: original_graph_component_map_edit_log
limits: explicit_fail_or_flag_when_reached
```

### Decisions to settle before coding

Choose isotope-aware or isotope-blind search products; standalone exclusion behavior; the metal/coordination domain; zwitterion depiction; stable-radical behavior; a historical ordered rule set or a new canonical tautomer selector; and the failure policy. These choices change outputs and should be configuration, not hidden library defaults.

### Access and reproducibility

The principal MS-Ready paper, associated QSAR paper, relevant InChI material, exclusion data, reaction supplement and downloadable workflow were accessible without a paywall. No essential inaccessible paper is needed for this reference. The open questions are runtime conformance and the exact current production standardizer, rather than missing paper access.

To reproduce v2.5.8 exactly, the remaining work is to run its pinned environment and resolve the saved-column routing, reaction matching and identifier serialization against actual outputs. To build a reliable new profile, adopt the engineering contract above and document deviations. The companion archive makes these choices and their original rule sources reviewable.

## 16 Sources and companion files

References were checked on 8 October 2026. Prose is paraphrased; examples, architecture and acceptance tests are new implementation guidance. Source reaction/exclusion data retain their provenance. The archive README distinguishes original assets from extracted inventories and previews.

[1] McEachran AD et al. 2018. MS-Ready structures for non-targeted high-resolution mass spectrometry screening studies. Journal of Cheminformatics 10, 45.

<https://doi.org/10.1186/s13321-018-0299-2>

[2] US EPA. Chemicals Dashboard Help Batch Search. Page updated 24 March 2026.

<https://www.epa.gov/comptox-tools/chemicals-dashboard-help-batch-search>

[3] Mansouri K. MS-ready repository and v2.5.8 release. Workflow, sample input/output and release metadata.

<https://github.com/kmansouri/MS-ready/releases/tag/v2.5.8>

[4] Mansouri K et al. 2024. Free and open-source QSAR-ready workflow for automated standardization of chemical structures in support of QSAR modeling. Journal of Cheminformatics 16, 19.

<https://doi.org/10.1186/s13321-024-00814-3>

[5] Additional file 2 to [4]. Rules applied in the standardization process. Reaction-format text, a QSAR profile.

<https://media.springernature.com/original/springer-static/esm/art%3A10.1186%2Fs13321-024-00814-3/MediaObjects/13321_2024_814_MOESM2_ESM.txt>

[6] EPAM Indigo. Feature-removal implementation, inspected source snapshot.

<https://github.com/epam/Indigo/blob/master/utils/indigo-knime/com.epam.indigo.knime.plugin/src/com/epam/indigo/knime/fremover/IndigoFeatureRemoverUtils.java>

[7] InChI Trust. Technical FAQ. Relevant topics: standard representation, mobile H, salts/organometallics, charge, and structure reconstruction. Historical version numbers on the FAQ are not treated as current software versions.

<https://www.inchi-trust.org/technical-faq/>

[8] Additional file 1 to [1]. MS-Ready exclusion list, 32-record SDF.

<https://media.springernature.com/original/springer-static/esm/art%3A10.1186%2Fs13321-018-0299-2/MediaObjects/13321_2018_299_MOESM1_ESM.sdf>

[9] Mansouri K et al. 2016. CERAPP Collaborative Estrogen Receptor Activity Prediction Project. Background for the normalization family.

<https://pmc.ncbi.nlm.nih.gov/articles/PMC4937869/>

[10] Sitzmann M, Ihlenfeldt WD, Nicklaus MC. 2010. Tautomerism in large databases. Journal of Computer-Aided Molecular Design 24, 521-551.

<https://doi.org/10.1007/s10822-010-9346-4>

[11] McEachran AD et al. 2020. Revisiting Five Years of CASMI Contests with EPA Identification Tools. Metabolites 10, 260.

<https://doi.org/10.3390/metabo10060260>

[12] EPAM Indigo. IndigoMoleculeTransformNodeModel. Current source inspected for reaction-table sequencing.

<https://github.com/epam/Indigo/blob/master/utils/indigo-knime/com.epam.indigo.knime.plugin/src/com/epam/indigo/knime/transform/IndigoMoleculeTransformNodeModel.java>

### Companion archive contents

connected_rule_inventory.json and mrv/: original connected reaction definitions and non-executable previews. exclusion_list_v2_5_8.json/.csv and exclusion_list_2018_original.sdf: exclusion data. workflow_configuration/: saved node settings and graph connections. sample_input/ and sample_output/: unchanged release fixtures. qsar_rules_2024_original_NOT_msready.txt: later related rules. README.txt and manifest.json: interpretation, sources, hashes and inspection scope.
