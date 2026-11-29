"""Installed Native MSReady: complete typed evidence and ordered batches."""

import operator
import pickle

import pytest
import cosmolkit as ck


def mapping(value):
    return (value.atoms.old_to_new, value.atoms.new_to_old,
            value.bonds.old_to_new, value.bonds.new_to_old)


def origin(value):
    return (value.input_component, value.component_index, value.final_component_index,
            value.atom_indices, value.bond_indices, mapping(value.topology_mapping),
            [(h.input_atom_row, int(h.kind.tag), h.kind.input_parent_row,
              h.kind.output_atom_row, h.kind.isotope) for h in value.hydrogen_dispositions])


def event(value):
    return (int(value.kind), int(value.stage), value.rule_id, value.appearance_order,
            (value.location.input_component, value.location.component_index,
             value.location.rule_id, value.location.atom_indices,
             value.location.bond_indices, value.location.owner_category),
            value.donor_input_row, value.acceptor_input_row,
            (int(value.carrier.tag), value.carrier.input_atom_row, value.carrier.isotope),
            value.delta_hydrogens, value.delta_charge, value.atom_charge_deltas,
            value.hydrogen_counts_before, value.radical_electrons_before,
            value.radical_electrons_after, value.formula_before, value.formula_after,
            value.total_charge_before, value.total_charge_after, mapping(value.topology_mapping))


def group_kind(kind):
    for name in ("Data", "Superatom", "MultipleGroup", "StructuralRepeatUnit", "Monomer",
                 "Copolymer", "Crosslink", "Graft", "Modification", "Mer", "AnyPolymer",
                 "MixtureComponent", "Mixture", "Formulation"):
        if kind == getattr(ck.SubstanceGroupKind, name):
            return (name, None)
    assert kind.generic_value is not None
    return ("Generic", kind.generic_value)


def topology(value):
    atoms = [(a.id, degree, a.atomic_number, a.formal_charge,
              a.explicit_hydrogens, a.chiral_tag_code, a.isotope, a.atom_map,
              a.is_aromatic, a.no_implicit, int(a.hybridization), a.radical_electrons,
              a.cip_neighbor_order, a.cip_rank) for a, degree in zip(value.atoms, value.degrees, strict=True)]
    bonds = [(b.id, b.begin, b.end, b.stereo_atoms, b.order_code,
              b.direction_code, b.stereo_code, b.is_aromatic, b.is_conjugated,
              b.cip_neighbor_order) for b in value.bonds]
    groups = [(g.id.index, group_kind(g.kind),
               None if g.display is None else [b.points for b in g.display.brackets],
               [(c.bond, c.vector) for c in g.cstates], g.head_crossing_bonds,
               g.crossing_bond_correspondence) for g in value.substance_groups]
    stereo = [(g.id, g.write_id, int(g.kind), g.atoms, g.bonds) for g in value.stereo_groups]
    return atoms, bonds, groups, stereo


def property_value(value):
    getters = {int(ck.PropertyValueKind.String): "as_string", int(ck.PropertyValueKind.Int): "as_int",
               int(ck.PropertyValueKind.UInt): "as_uint", int(ck.PropertyValueKind.IntVector): "as_int_vector",
               int(ck.PropertyValueKind.Double): "as_double", int(ck.PropertyValueKind.Bool): "as_bool",
               int(ck.PropertyValueKind.StringVector): "as_string_vector_bytes"}
    kind = int(value.kind)
    return kind, getattr(value, getters[kind])()


def properties(value):
    return (value.name, [(key, property_value(item), value.is_prop_computed(key))
                           for key, item in value.props.items()],
            value.computed_prop_names, value.sdf_data_fields,
            [(int(item.target), item.name,
              [None if v is None else property_value(v) for v in item.values])
             for item in value.sdf_property_lists])


def original(value):
    return None if value is None else (topology(value.topology), properties(value.properties))


def exclusion(x):
    return (x.source_id, x.source_sha256, x.source_field, x.template_id, x.adaptation_id,
            x.comparison_only, x.matched_formula, x.matched_formal_charge, origin(x.origin),
            x.atom_mappings, x.folded_hydrogen_mappings, x.reason)


def failure(value):
    evidence = value.evidence
    loc = evidence.location
    return (int(value.kind), int(value.stage), value.context, original(value.original),
            (evidence.input_link.record_id, evidence.input_link.original_smiles,
             evidence.input_link.source_smiles),
            (loc.input_component, loc.component_index, loc.rule_id, loc.atom_indices,
             loc.bond_indices, loc.owner_category),
            [exclusion(x) for x in evidence.exclusions], [event(e) for e in evidence.events],
            [(w.code, w.message) for w in evidence.warnings])


def snapshot(result):
    return (
        (result.input_link.record_id, result.input_link.original_smiles, result.input_link.source_smiles),
        (result.run_info.profile_id, result.run_info.profile_version, result.run_info.behavior,
         result.run_info.rule_sha256, result.run_info.exclusion_sha256,
         result.run_info.exclusion_variants_sha256, result.run_info.nitrate_templates_sha256,
         result.run_info.inchi_engine_version,
         tuple(getattr(result.run_info.writer_params, key) for key in
               ("isomeric_smiles", "kekule", "canonical", "clean_stereo", "rooted_at_atom",
                "all_bonds_explicit", "all_hydrogens_explicit", "include_dative_bonds",
                "ignore_atom_map_numbers"))),
        int(result.status.tag),
        [(p.canonical_smiles, p.inchi, p.inchi_key, p.formula, p.formal_charge,
          p.neutral_atom_mass, p.multiplicity,
          (p.identifier.engine_version, p.identifier.return_code, p.identifier.message,
           p.identifier.log, p.identifier.diagnostics),
          [(e.atomic_number, e.isotope, e.count) for e in p.isotope_composition],
          [origin(o) for o in p.origins], topology(p.topology))
         for p in result.products],
        [exclusion(x) for x in result.exclusions],
        [event(e) for e in result.events], [(w.code, w.message) for w in result.warnings],
        [(d.input_atom_row, int(d.kind.tag), d.kind.product_index, d.kind.origin_index,
          d.kind.output_atom_row, d.kind.input_parent_row, d.kind.exclusion_indices)
         for d in result.atom_dispositions],
        original(result.original),
    )


def test_complete_products_origins_and_readonly_detached_values():
    result = ck.msready_from_smiles("CCO.CCO.CN", ck.MsReadyParams(record_id="r1", original_smiles="archive"))
    assert result.status.tag == ck.MsReadyStatusTag.Products
    assert len(result.products) == 2
    assert sum(p.multiplicity for p in result.products) == 3
    assert result.input_link.source_smiles == "CCO.CCO.CN"
    assert result.input_link.original_smiles == "archive"
    assert result.input_link.record_id == "r1"
    assert result.run_info.behavior == "Native"
    for product in result.products:
        assert product.inchi.startswith("InChI=1S/") and len(product.inchi_key) == 27
        assert product.multiplicity == len(product.origins)
        assert isinstance(product.identifier.message, bytes)
        assert isinstance(product.identifier.log, bytes)
        assert product.formula and product.neutral_atom_mass > 0
        for item in product.origins:
            assert isinstance(item.topology_mapping.atoms.old_to_new, list)
            assert isinstance(item.topology_mapping.bonds.new_to_old, list)
    before = snapshot(result)
    products = result.products
    products.clear()
    first = result.products[0]
    indices = first.origins[0].atom_indices
    indices.clear()
    assert snapshot(result) == before
    with pytest.raises(AttributeError):
        setattr(result.input_link, "record_id", "changed")


def test_no_eligible_and_radical_exclusion_evidence():
    result = ck.msready_from_smiles("[Na+].[Cl-]")
    assert result.status.tag == ck.MsReadyStatusTag.NoEligibleComponent
    assert result.status.products == [] and result.products == []
    assert result.exclusions
    assert len(result.atom_dispositions) == len(result.original.topology.atoms)
    assert all(d.kind.tag == ck.MsReadyAtomDispositionTag.Excluded for d in result.atom_dispositions)
    radical = ck.msready_from_smiles("[CH3]")
    assert any(e.kind == ck.MsReadyEventKind.ParserRadicalInitialization for e in radical.events)
    snapshot(radical)


def test_hydrogen_dispositions_and_events_preserve_variant_payloads():
    ordinary = ck.msready_from_smiles("[H]OCC")
    folded = ordinary.products[0].origins[0].hydrogen_dispositions[0]
    assert folded.kind.tag == ck.MsReadyHydrogenDispositionTag.FoldedInto
    assert folded.kind.input_parent_row is not None
    assert ordinary.atom_dispositions[0].kind.tag == ck.MsReadyAtomDispositionTag.FoldedHydrogen
    isotope = ck.msready_from_smiles("[2H]OCC")
    retained = isotope.products[0].origins[0].hydrogen_dispositions[0]
    assert retained.kind.tag == ck.MsReadyHydrogenDispositionTag.RetainedIsotope
    assert retained.kind.output_atom_row is not None and retained.kind.isotope == 2
    salt = ck.msready_from_smiles("CC(=O)O[Na]")
    assert any(item.kind == ck.MsReadyEventKind.AlkaliDisconnection for item in salt.events)
    assert salt.exclusions and any(d.kind.tag == ck.MsReadyAtomDispositionTag.Excluded for d in salt.atom_dispositions)
    for result in (ordinary, isotope, salt, ck.msready_from_smiles("C=C(O)C")):
        snapshot(result)


def test_isotope_and_stereo_native_semantics():
    isotope = ck.msready_from_smiles("C[13CH2]O")
    assert any(e.isotope == 13 for e in isotope.products[0].isotope_composition)
    assert isotope.products[0].inchi_key != ck.msready_from_smiles("CCO").products[0].inchi_key
    assert ck.msready_from_smiles("C/C=C/C").products[0].inchi_key == ck.msready_from_smiles("C/C=C\\C").products[0].inchi_key


def test_failure_preserves_actual_source_archival_text_and_partial_evidence():
    params = ck.MsReadyParams(record_id="record", original_smiles="archived")
    with pytest.raises(ck.MsReadyFailure) as caught:
        ck.msready_from_smiles("C>>O", params)
    error = caught.value
    assert error.kind == ck.MsReadyFailureKind.InvalidInput
    assert error.stage == ck.MsReadyStage.Input
    assert error.original is None
    assert error.evidence.input_link.source_smiles == "C>>O"
    assert error.evidence.input_link.original_smiles == "archived"
    assert error.evidence.location.owner_category
    with pytest.raises(ck.MsReadyFailure) as caught:
        ck.msready_from_smiles("O.CN(=O)(=O)C")
    assert caught.value.kind == ck.MsReadyFailureKind.InvalidValence
    assert caught.value.original is not None
    assert caught.value.evidence.exclusions
    assert caught.value.evidence.location.input_component == 1
    assert caught.value.evidence.location.atom_indices == [2]


def test_molecule_projection_and_limit_failures():
    mol = ck.Molecule.from_smiles("CCO.CCO.CN")
    before = mol.to_smiles()
    result = mol.with_msready()
    assert len(result.products) == 2
    assert result.input_link.source_smiles is None
    assert mol.to_smiles() == before
    with pytest.raises(ck.MsReadyFailure) as caught:
        mol.with_msready_with_params(ck.MsReadyParams(max_edits=0))
    assert caught.value.kind == ck.MsReadyFailureKind.InvalidInput
    assert mol.to_smiles() == before


def test_ordered_batch_full_payload_and_parameter_alignment():
    smiles = ["CCO.CCO.CN", "C>>O", "[Na+].[Cl-]", "O.CN(=O)(=O)C", "C[13CH2]O", "[CH3]"]
    params = [ck.MsReadyParams(record_id=f"r{i}", original_smiles=f"archive{i}") for i in range(len(smiles))]
    expected = []
    for text, param in zip(smiles, params):
        try:
            expected.append(snapshot(ck.msready_from_smiles(text, param)))
        except ck.MsReadyFailure as error:
            expected.append(failure(error))
    for jobs in (None, 1, 2, 4):
        output = ck.msready_from_smiles_list(smiles, params, execution=ck.MsReadyBatchParams(n_jobs=jobs))
        assert output.valid_mask == [True, False, True, False, True, True]
        assert [r.index for r in output.records] == list(range(len(smiles)))
        for record, wanted in zip(output.records, expected):
            if record.result is not None:
                assert record.error is None
                assert snapshot(record.result) == wanted
            else:
                error = record.error
                assert isinstance(error, ck.MsReadyFailure)
                assert failure(error) == wanted
    shared = ck.MsReadyParams(record_id="shared")
    batch = ck.msready_from_smiles_list(["CCO", "C>>O"], shared)
    result = batch.records[0].result
    error = batch.records[1].error
    assert result is not None and result.input_link.record_id == "shared"
    assert error is not None and error.evidence.input_link.record_id == "shared"
    assert ck.msready_from_smiles_list([]).records == []
    with pytest.raises(ValueError):
        ck.msready_from_smiles_list([], [shared])
    with pytest.raises(ValueError):
        ck.msready_from_smiles_list([], execution=ck.MsReadyBatchParams(n_jobs=0))
    with pytest.raises(TypeError):
        getattr(ck, "msready_from_smiles_list")(["CCO", 4])


def test_property_string_vector_accessors_are_public():
    value = ck.PropertyValue.StringVector(["alpha", "x\0y", "é"])
    assert value.as_string_vector() == ["alpha", "x\0y", "é"]
    assert value.as_string_vector_bytes() == [b"alpha", b"x\0y", "é".encode()]
    with pytest.raises(ck.PropertyValueError):
        ck.PropertyValue.Int(1).as_string_vector_bytes()


def test_group_bearing_failure_original_snapshot_preserves_typed_kinds():
    builder = ck.MoleculeBuilder.new()
    element = ck.Element.from_symbol("C")
    assert element is not None
    builder.add_atom(ck.AtomSpec.new(element))
    for index, kind in enumerate((ck.SubstanceGroupKind.Data, ck.SubstanceGroupKind.Superatom)):
        builder.add_substance_group(ck.SubstanceGroup.new(ck.SubstanceGroupId.new(index), kind))
    molecule = builder.build()
    with pytest.raises(ck.MsReadyFailure) as caught:
        molecule.with_msready()
    assert caught.value.kind == ck.MsReadyFailureKind.UnsupportedChemistry
    assert caught.value.original is not None
    groups = topology(caught.value.original.topology)[2]
    assert [group[1] for group in groups] == [("Data", None), ("Superatom", None)]
    assert failure(caught.value)[3] is not None


def test_projected_enums_use_shared_readonly_and_pickle_protocol():
    for cls, name in [(ck.MsReadyStage, "Validation"),
                      (ck.MsReadyFailureKind, "InvalidInput"),
                      (ck.MsReadyEventKind, "GroupRewrite"),
                      (ck.MsReadyStatusTag, "Products"),
                      (ck.MsReadyProtonCarrierTag, "Reservoir"),
                      (ck.MsReadyHydrogenDispositionTag, "Retained"),
                      (ck.MsReadyAtomDispositionTag, "Excluded"),
                      (ck.FingerprintFamily, "Morgan"),
                      (ck.FingerprintInputStage, "Parse"),
                      (ck.FingerprintBatchOrigin, "Generated")]:
        member = getattr(cls, name)
        assert cls.names[name] == member and cls.values[int(member)] == member
        assert member.name == name and cls(int(member)) == member
        assert pickle.loads(pickle.dumps(member)) == member
        with pytest.raises(AttributeError):
            setattr(cls.names, name, member)
        with pytest.raises(TypeError):
            operator.setitem(getattr(cls, "names"), name, member)
