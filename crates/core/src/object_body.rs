use std::collections::HashSet;
use std::fmt;

use crate::belts::{class_kind, is_power_line};
use crate::error::{SbpError, SbpResult};
use crate::io::{BinIn, SizeField, StringSite};
use crate::locale::t;
use crate::vectors::{Vector3d, Vector4d};

/// Ein FSplinePointData-Wert (Location + ArriveTangent + LeaveTangent, double-Vektoren in cm).
#[derive(Clone, Copy, Debug, Default)]
pub struct SplinePoint {
    pub location: Vector3d,
    pub arrive_tangent: Vector3d,
    pub leave_tangent: Vector3d,
}

/// Ein Unreal-ObjectReference (Levelpfad + Objektpfad).
#[derive(Clone, Debug, Default)]
pub struct ObjectRef {
    pub level_name: String,
    pub path_name: String,
}

impl fmt::Display for ObjectRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ObjectRef {{ LevelName = {}, PathName = {} }}", self.level_name, self.path_name)
    }
}

/// Ein Inventar-Eintrag (StructProperty InventoryItem) – wird nur gelesen, nie geschrieben.
#[derive(Clone, Debug)]
pub struct InventoryItem {
    pub item_name: String,
    pub type_path: String,
    pub properties: Vec<PropertyEntry>,
}

/// Ein geparster Property-Wert.
#[derive(Clone, Debug)]
pub enum Value {
    Bool(bool),
    Byte(u8),
    I32(i32),
    U32(u32),
    I64(i64),
    F32(f32),
    F64(f64),
    Str(String),
    Object(ObjectRef),
    Vec3(Vector3d),
    Vec4(Vector4d),
    Spline(SplinePoint),
    Inventory(InventoryItem),
    /// Elemente eines ArrayProperty / SetProperty.
    Items(Vec<Value>),
    /// Verschachtelte Property-Liste (NestedStructTypes, Struct-Arrays, InventoryItem-Wert).
    Nested(Vec<PropertyEntry>),
    Map(Vec<(Value, Value)>),
    Pair([u64; 2]),
    Triple([i32; 3]),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Bool(v) => write!(f, "{}", if *v { "True" } else { "False" }),
            Value::Byte(v) => write!(f, "{v}"),
            Value::I32(v) => write!(f, "{v}"),
            Value::U32(v) => write!(f, "{v}"),
            Value::I64(v) => write!(f, "{v}"),
            Value::F32(v) => write!(f, "{v}"),
            Value::F64(v) => write!(f, "{v}"),
            Value::Str(v) => write!(f, "{v}"),
            Value::Object(v) => write!(f, "{v}"),
            Value::Vec3(v) => write!(f, "{v}"),
            Value::Vec4(v) => write!(f, "{v}"),
            Value::Spline(v) => write!(f, "SplinePoint {{ {}, {}, {} }}", v.location, v.arrive_tangent, v.leave_tangent),
            Value::Inventory(v) => write!(f, "InventoryItem {{ {} }}", v.item_name),
            Value::Items(items) => write!(f, "[{}]", items.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")),
            Value::Nested(props) => write!(
                f,
                "[{}]",
                props.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", ")
            ),
            Value::Map(entries) => write!(
                f,
                "[{}]",
                entries.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(", ")
            ),
            Value::Pair(v) => write!(f, "{}, {}", v[0], v[1]),
            Value::Triple(v) => write!(f, "{}, {}, {}", v[0], v[1], v[2]),
        }
    }
}

/// Ein gelesener Property-Eintrag. `sub_type` ist je nach Typ der Array-InnerType,
/// der Struct-Name oder der Enum-Name (steht im Blueprint immer im Property-Header).
/// Bei Structs mit verschachtelter Property-Liste ist `value` eine Nested-Liste;
/// bei unverstandenen Typen wurde nur die propertySize übersprungen.
#[derive(Clone, Debug)]
pub struct PropertyEntry {
    pub name: String,
    pub type_name: String,
    pub sub_type: Option<String>,
    pub value: Option<Value>,
    /// Offset des Namens im Blob und die deklarierte Größe des Wertes (Fehlersuche).
    pub name_offset: usize,
    pub property_size: i32,
    /// Wert nicht geparst, nur anhand der deklarierten Größe übersprungen.
    pub skipped: bool,
}

impl PropertyEntry {
    pub fn nested(&self) -> Option<&Vec<PropertyEntry>> {
        match &self.value {
            Some(Value::Nested(props)) => Some(props),
            _ => None,
        }
    }
}

impl fmt::Display for PropertyEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sub = match &self.sub_type {
            Some(s) => format!("<{s}>"),
            None => String::new(),
        };
        let value = if self.skipped {
            t("(übersprungen)", "(skipped)")
        } else {
            match &self.value {
                Some(v) => v.to_string(),
                None => "null".to_string(),
            }
        };
        write!(f, "{}: {}{} = {}", self.name, self.type_name, sub, value)
    }
}

/// Structs, deren Wert eine verschachtelte Property-Liste ist (Save/Blueprint-Praxis).
fn nested_struct_types() -> HashSet<&'static str> {
    [
        "BlueprintCategoryRecord",
        "BlueprintRecord",
        "BlueprintSubCategoryRecord",
        "BoomBoxPlayerState",
        "CachedPlayerInfo",
        "CachedPlayerPlatformInfo",
        "DockingStationVehicleTracking",
        "DroneDockingStateInfo",
        "DroneTripInformation",
        "ElevatorFloorStopInfo",
        "FactoryCustomizationColorSlot",
        "FactoryCustomizationData",
        "FeetOffset",
        "FGCachedConnectedWire",
        "FGDroneFuelRuntimeData",
        "FGPlayerPortalData",
        "FGPortalCachedFactoryTickData",
        "GCheckmarkUnlockData",
        "GlobalColorPreset",
        "GlobalPrefabIconElementSaveData",
        "HardDriveData",
        "HighlightedMarkerPair",
        "Hotbar",
        "InventoryStack",
        "InventoryToRespawnWith",
        "ItemAmount",
        "LightSourceControlData",
        "LocalUserNetIdBundle",
        "MapMarker",
        "MessageData",
        "MiniGameResult",
        "PanelSelectionData",
        "PersistentGlobalIconId",
        "PhaseCost",
        "PlayerCustomizationData",
        "PlayerRules",
        "PrefabIconElementSaveData",
        "PrefabTextElementSaveData",
        "ProjectAssemblyLaunchSequenceValue",
        "ResearchData",
        "ResearchTime",
        "ResourceSinkHistory",
        "ScannableObjectData",
        "ScannableResourcePair",
        "SchematicCost",
        "ShoppingListBlueprintEntry",
        "ShoppingListClassEntry",
        "ShoppingListRecipeEntry",
        "ShoppingListSettings",
        "SpawnData",
        "SplinePointData",
        "SplitterSortRule",
        "SubCategoryMaterialDefault",
        "SwitchData",
        "TimeTableStop",
        "TopLevelAssetPath",
        "TimerHandle",
        "TrainDockingRuleSet",
        "TrainSimulationData",
        "Transform",
        "VehiclePathBlock",
        "VehiclePathBlockReference",
        "VehiclePathSegmentValidationData",
        "VehiclePathValidationInfo",
        "Vector_NetQuantize",
        "WireInstance",
    ]
    .into_iter()
    .collect()
}

/// Liest den Daten-Blob eines Blueprint-Objekts (Aktor oder Komponente) – nur lesend,
/// die Blöcke selbst werden byte-genau unverändert zurückgeschrieben.
///
/// Layout (bestätigt durch GreyHak, sat_sav_parse/sbp_parse.py):
/// Aktor = ObjectReference (Bau-Subsystem) + uint32 Komponentenanzahl + ObjectReferences
///         + uint8 serializationControl (UE5Version ≥ 1011) + Properties + uint32(0)
///         + Schwanz: bei Förderbändern/Aufzügen uint32(0), bei Stromleitungen zwei ObjectReferences.
/// Komponente = serializationControl + Properties + uint32(0) + uint32(0).
///
/// Die Property-Grammatik ist der lesende Port von sav_parse.py::parseProperties für
/// UE5Version ≥ 1012 (Property-Header-Modus); der alte Modus (PropertyIndex statt Header)
/// ist sinngemäß mit portiert, wird von aktuellen Blueprints aber nicht verwendet.
pub struct ObjectBody<'a> {
    io: BinIn<'a>,
    blob_len: usize,
    ue5_version: u32,

    pub properties: Vec<PropertyEntry>,
    pub parent: ObjectRef,
    pub component_references: Vec<ObjectRef>,
    pub power_line_ends: Vec<ObjectRef>,

    /// Alle deklarierten Wertgrößen (propertySize), blob-relativ – zum Nachziehen nach Längenänderungen.
    pub size_fields: Vec<SizeField>,

    /// Anzahl Bytes, die nach dem erwarteten Ende des Blobs übrig blieben (0 = sauber gelesen).
    pub trailing_bytes: i64,
}

impl<'a> ObjectBody<'a> {
    pub fn new(blob: &'a [u8], ue5_version: u32) -> Self {
        let mut io = BinIn::new(blob);
        // Jede gelesene FString-Stelle wird mitgezählt (Offset des Längenfelds, blob-relativ).
        io.record_strings = true;

        Self {
            io,
            blob_len: blob.len(),
            ue5_version,
            properties: Vec::new(),
            parent: ObjectRef::default(),
            component_references: Vec::new(),
            power_line_ends: Vec::new(),
            size_fields: Vec::new(),
            trailing_bytes: 0,
        }
    }

    /// Alle FString-Stellen dieses Blobs (Offset des Längenfelds, blob-relativ).
    pub fn string_sites(&self) -> &[StringSite] {
        &self.io.sites
    }

    pub fn pos(&self) -> usize {
        self.io.pos
    }

    fn use_property_header(&self) -> bool {
        self.ue5_version >= 1012
    }

    pub fn parse(&mut self, is_actor: bool, type_path: &str) -> SbpResult<()> {
        if is_actor {
            self.parent = self.read_object_ref()?;

            let component_count = self.io.read_i32()?;
            if !(0..=4096).contains(&component_count) {
                return Err(SbpError::new(t(
                    &format!("Komponentenanzahl {component_count} unplausibel bei {type_path}."),
                    &format!("Implausible component count {component_count} for {type_path}."),
                )));
            }

            for _ in 0..component_count {
                let reference = self.read_object_ref()?;
                self.component_references.push(reference);
            }
        }

        if self.ue5_version >= 1011 {
            self.io.expect_byte(0, "serializationControl")?;
        }

        self.parse_properties(type_path)?;

        self.io.expect_u32(0, &t("Properties-Abschluss", "end of properties"))?;

        if is_actor {
            if is_power_line(type_path) {
                let first = self.read_object_ref()?;
                let second = self.read_object_ref()?;
                self.power_line_ends.push(first);
                self.power_line_ends.push(second);
            } else if class_kind(type_path).is_some() {
                // Förderbänder und Aufzüge hängen in Blueprints keine Items auf: Anzahl 0.
                self.io.expect_u32(
                    0,
                    &t("Gürtel-/Aufzug-Schwanz (Item-Anzahl)", "belt/elevator tail (item count)"),
                )?;
            }
        } else {
            self.io.expect_u32(0, &t("Komponenten-Abschluss", "end of components"))?;
        }

        self.trailing_bytes = self.blob_len as i64 - self.io.pos as i64;
        Ok(())
    }

    // ------------------------------------------------------------- Properties

    fn parse_properties(&mut self, context: &str) -> SbpResult<()> {
        loop {
            let name_raw = self.io.read_fstring()?;
            let name = name_raw.text.clone();
            if name == "None" {
                return Ok(());
            }
            if name.is_empty() {
                return Err(SbpError::new(t(
                    &format!("Leerer Property-Name in {context} bei Offset {}.", self.io.pos - 4),
                    &format!("Empty property name in {context} at offset {}.", self.io.pos - 4),
                )));
            }
            let name_offset = self.io.pos - name_raw.raw.len();

            let type_name = self.io.read_fstring()?.text.clone();
            let mut sub_type: Option<String> = None;
            let mut enum_name: Option<String> = None;

            if self.use_property_header() {
                let header_type_a = self.io.read_u32()?;
                match header_type_a {
                    0 => {}

                    1 => match type_name.as_str() {
                        "ArrayProperty" => {
                            sub_type = Some(self.io.read_fstring()?.text.clone()); // InnerType des Arrays
                            match self.io.read_u32()? {
                                1 => {
                                    enum_name = Some(self.io.read_fstring()?.text.clone()); // structureSubType
                                    self.read_package_name()?;
                                }
                                2 => {
                                    enum_name = Some(self.io.read_fstring()?.text.clone()); // EnumName der Elemente
                                    self.read_package_name()?;
                                    self.io.expect_string(
                                        "ByteProperty",
                                        &t("ArrayProperty-Enum-Abschluss", "end of ArrayProperty enum"),
                                    )?;
                                    self.io.expect_u32(
                                        0,
                                        &t("ArrayProperty-Enum-Flags", "ArrayProperty enum flags"),
                                    )?;
                                }
                                _ => {
                                    // Andere Kennzahlen kommen vor (z. B. Object-Arrays); dann gibt es
                                    // keinen weiteren Typnamen, und die Elemente werden über propertySize übersprungen.
                                }
                            }
                        }

                        "ByteProperty" | "SetProperty" | "StructProperty" => {
                            sub_type = Some(self.io.read_fstring()?.text.clone()); // Enum-Name, Set-Typ bzw. Struct-Typ
                            self.read_package_name()?;
                        }

                        _ => {}
                    },

                    2 => match type_name.as_str() {
                        "EnumProperty" => {
                            enum_name = Some(self.io.read_fstring()?.text.clone());
                            self.read_package_name()?;
                            self.io.expect_string("ByteProperty", &t("EnumProperty-Abschluss", "end of EnumProperty"))?;
                            self.io.expect_u32(0, &t("EnumProperty-Flags", "EnumProperty flags"))?;
                        }

                        "MapProperty" => {
                            sub_type = Some(self.io.read_fstring()?.text.clone()); // KeyType
                            if self.io.read_u32()? != 0 {
                                self.io.expect_string("IntVector", "MapProperty-KeyTypeName")?;
                                self.read_package_name()?;
                            }
                            enum_name = Some(self.io.read_fstring()?.text.clone()); // ValueType
                            if self.io.read_u32()? != 0 {
                                let _ = self.io.read_fstring()?;
                                self.read_package_name()?;
                            }
                        }

                        _ => {}
                    },

                    _ => {
                        return Err(SbpError::new(t(
                            &format!(
                                "propertyHeaderTypeA {header_type_a} bei '{name}' ({type_name}), Offset {}.",
                                self.io.pos - 4
                            ),
                            &format!(
                                "propertyHeaderTypeA {header_type_a} for '{name}' ({type_name}), offset {}.",
                                self.io.pos - 4
                            ),
                        )))
                    }
                }
            }

            let property_size = self.io.read_i32()?;
            let size_at = self.io.pos - 4; // Offset dieses Größenfelds (für Längenkorrekturen)

            if !self.use_property_header() {
                let _ = self.io.read_u32()?; // propertyIndex (kein echter Index)
            }

            let entry = match type_name.as_str() {
                "BoolProperty" => self.read_bool_property(&name, property_size, size_at)?,
                "ByteProperty" => self.read_byte_property(&name, sub_type.clone(), property_size, size_at)?,
                "Int8Property" => self.read_guid_value(&name, &type_name, Value::Byte, property_size, size_at)?,
                "IntProperty" => self.read_guid_value(&name, &type_name, Value::I32, property_size, size_at)?,
                "UInt32Property" => self.read_guid_value(&name, &type_name, Value::U32, property_size, size_at)?,
                "Int64Property" => self.read_guid_value(&name, &type_name, Value::I64, property_size, size_at)?,
                "FloatProperty" => self.read_guid_value(&name, &type_name, Value::F32, property_size, size_at)?,
                "DoubleProperty" => self.read_guid_value(&name, &type_name, Value::F64, property_size, size_at)?,
                "EnumProperty" => self.read_enum_property(&name, enum_name.clone(), property_size, size_at)?,
                "StrProperty" | "NameProperty" => {
                    self.read_guid_value_str(&name, &type_name, property_size, size_at)?
                }
                "TextProperty" => self.read_text_property(&name, property_size, size_at)?,
                "ObjectProperty" => self.read_guid_value_object(&name, &type_name, property_size, size_at)?,
                "SoftObjectProperty" => self.read_guid_value_soft_object(&name, &type_name, property_size, size_at)?,
                "ArrayProperty" => self.read_array_property(&name, sub_type.clone(), enum_name.clone(), property_size, size_at)?,
                "StructProperty" => self.read_struct_property(&name, sub_type.clone(), property_size, size_at)?,
                "SetProperty" => self.read_set_property(&name, sub_type.clone(), property_size, size_at)?,
                "MapProperty" => self.read_map_property(&name, sub_type.clone(), enum_name.clone(), property_size, size_at)?,
                _ => self.skip_property(&name, &type_name, property_size)?,
            };

            let mut entry = entry;
            entry.name_offset = name_offset;
            entry.property_size = property_size;
            self.properties.push(entry);
        }
    }

    /// Unbekannter Typ: Wert nicht interpretiert, nur die deklarierte Größe übersprungen.
    fn skip_property(&mut self, name: &str, type_name: &str, property_size: i32) -> SbpResult<PropertyEntry> {
        let start = self.io.pos;
        self.io.seek_size(start, property_size)?;
        Ok(PropertyEntry {
            name: name.to_string(),
            type_name: type_name.to_string(),
            sub_type: None,
            value: None,
            name_offset: 0,
            property_size,
            skipped: true,
        })
    }

    /// Liest einen Wert nach dem Muster "uint8 hasPropertyGuid + Wert" und prüft die deklarierte Größe.
    fn read_guid_value<T, F>(
        &mut self,
        name: &str,
        type_name: &str,
        read: F,
        property_size: i32,
        size_at: usize,
    ) -> SbpResult<PropertyEntry>
    where
        F: FnOnce(T) -> Value,
        T: ReadValue,
    {
        self.io.expect_byte(0, &t(&format!("hasPropertyGuid von '{name}'"), &format!("hasPropertyGuid of '{name}'")))?;
        let start = self.io.pos;
        let value = T::read(&mut self.io).map(read)?;
        self.check_size(name, type_name, start, property_size, Some(size_at))?;
        Ok(PropertyEntry {
            name: name.to_string(),
            type_name: type_name.to_string(),
            sub_type: None,
            value: Some(value),
            name_offset: 0,
            property_size,
            skipped: false,
        })
    }

    fn read_guid_value_str(&mut self, name: &str, type_name: &str, property_size: i32, size_at: usize) -> SbpResult<PropertyEntry> {
        self.io.expect_byte(0, &t(&format!("hasPropertyGuid von '{name}'"), &format!("hasPropertyGuid of '{name}'")))?;
        let start = self.io.pos;
        let value = self.io.read_fstring()?.text.clone();
        self.check_size(name, type_name, start, property_size, Some(size_at))?;
        Ok(PropertyEntry {
            name: name.to_string(),
            type_name: type_name.to_string(),
            sub_type: None,
            value: Some(Value::Str(value)),
            name_offset: 0,
            property_size,
            skipped: false,
        })
    }

    fn read_guid_value_object(&mut self, name: &str, type_name: &str, property_size: i32, size_at: usize) -> SbpResult<PropertyEntry> {
        self.io.expect_byte(0, &t(&format!("hasPropertyGuid von '{name}'"), &format!("hasPropertyGuid of '{name}'")))?;
        let start = self.io.pos;
        let value = self.read_object_ref()?;
        self.check_size(name, type_name, start, property_size, Some(size_at))?;
        Ok(PropertyEntry {
            name: name.to_string(),
            type_name: type_name.to_string(),
            sub_type: None,
            value: Some(Value::Object(value)),
            name_offset: 0,
            property_size,
            skipped: false,
        })
    }

    fn read_guid_value_soft_object(&mut self, name: &str, type_name: &str, property_size: i32, size_at: usize) -> SbpResult<PropertyEntry> {
        self.io.expect_byte(0, &t(&format!("hasPropertyGuid von '{name}'"), &format!("hasPropertyGuid of '{name}'")))?;
        let start = self.io.pos;
        let value = self.read_soft_object_ref()?;
        self.check_size(name, type_name, start, property_size, Some(size_at))?;
        Ok(PropertyEntry {
            name: name.to_string(),
            type_name: type_name.to_string(),
            sub_type: None,
            value: Some(Value::Object(value)),
            name_offset: 0,
            property_size,
            skipped: false,
        })
    }

    /// BoolProperty: Größe 0, Wert ist ein Byte (kein GUID-Byte davor).
    fn read_bool_property(&mut self, name: &str, property_size: i32, size_at: usize) -> SbpResult<PropertyEntry> {
        let value = self.io.read_byte()?;
        if !self.use_property_header() {
            self.io.expect_byte(
                0,
                &t(&format!("hasPropertyGuid nach '{name}'"), &format!("hasPropertyGuid after '{name}'")),
            )?;
        }
        let start = self.io.pos;
        self.check_size(name, "BoolProperty", start, property_size, Some(size_at))?;
        Ok(PropertyEntry {
            name: name.to_string(),
            type_name: "BoolProperty".to_string(),
            sub_type: None,
            value: Some(Value::Bool(value != 0)),
            name_offset: 0,
            property_size,
            skipped: false,
        })
    }

    fn read_byte_property(&mut self, name: &str, header_enum: Option<String>, property_size: i32, size_at: usize) -> SbpResult<PropertyEntry> {
        let mut enum_name = header_enum;
        if !self.use_property_header() {
            enum_name = Some(self.io.read_fstring()?.text.clone()); // Alter Modus: Enum-Name steht beim Wert
        }

        self.io.expect_byte(0, &t(&format!("hasPropertyGuid von '{name}'"), &format!("hasPropertyGuid of '{name}'")))?;
        let start = self.io.pos;

        let value = match &enum_name {
            Some(name) if !name.is_empty() && name != "None" => Value::Str(self.io.read_fstring()?.text.clone()), // Enum mit Namen (z. B. EGamePhase)
            _ => Value::Byte(self.io.read_byte()?),
        };

        self.check_size(name, "ByteProperty", start, property_size, Some(size_at))?;
        Ok(PropertyEntry {
            name: name.to_string(),
            type_name: "ByteProperty".to_string(),
            sub_type: enum_name,
            value: Some(value),
            name_offset: 0,
            property_size,
            skipped: false,
        })
    }

    fn read_enum_property(&mut self, name: &str, enum_name: Option<String>, property_size: i32, size_at: usize) -> SbpResult<PropertyEntry> {
        let mut enum_name = enum_name;
        if enum_name.is_none() && !self.use_property_header() {
            enum_name = Some(self.io.read_fstring()?.text.clone());
        }

        self.io.expect_byte(0, &t(&format!("hasPropertyGuid von '{name}'"), &format!("hasPropertyGuid of '{name}'")))?;
        let start = self.io.pos;
        let value = self.io.read_fstring()?.text.clone();
        self.check_size(name, "EnumProperty", start, property_size, Some(size_at))?;
        Ok(PropertyEntry {
            name: name.to_string(),
            type_name: "EnumProperty".to_string(),
            sub_type: enum_name,
            value: Some(Value::Str(value)),
            name_offset: 0,
            property_size,
            skipped: false,
        })
    }

    fn read_text_property(&mut self, name: &str, property_size: i32, size_at: usize) -> SbpResult<PropertyEntry> {
        self.io.expect_byte(0, &t(&format!("hasPropertyGuid von '{name}'"), &format!("hasPropertyGuid of '{name}'")))?;
        let start = self.io.pos;

        let _ = self.io.read_u32()?; // TextFlags
        let history_type = self.io.read_byte()?;

        let value: Value = match history_type {
            255 => {
                // NONE
                let _ = self.io.read_u32()?; // bIsCultureInvariant
                Value::Str(self.io.read_fstring()?.text.clone())
            }
            0 => {
                // BASE
                let a = self.io.read_fstring()?.text.clone();
                let b = self.io.read_fstring()?.text.clone();
                let c = self.io.read_fstring()?.text.clone();
                Value::Str(format!("{a} | {b} | {c}"))
            }
            11 => {
                // STRING_TABLE_ENTRY
                let a = self.io.read_fstring()?.text.clone();
                let b = self.io.read_fstring()?.text.clone();
                Value::Str(format!("{a} : {b}"))
            }
            _ => {
                self.io.seek_size(start, property_size)?;
                return Ok(PropertyEntry {
                    name: name.to_string(),
                    type_name: "TextProperty".to_string(),
                    sub_type: Some(format!("historyType {history_type}")),
                    value: None,
                    name_offset: 0,
                    property_size,
                    skipped: true,
                });
            }
        };

        self.check_size(name, "TextProperty", start, property_size, Some(size_at))?;
        Ok(PropertyEntry {
            name: name.to_string(),
            type_name: "TextProperty".to_string(),
            sub_type: Some(format!("historyType {history_type}")),
            value: Some(value),
            name_offset: 0,
            property_size,
            skipped: false,
        })
    }

    fn read_array_property(
        &mut self,
        name: &str,
        array_type: Option<String>,
        structure_sub_type: Option<String>,
        property_size: i32,
        size_at: usize,
    ) -> SbpResult<PropertyEntry> {
        let mut array_type = array_type;
        if array_type.is_none() && !self.use_property_header() {
            array_type = Some(self.io.read_fstring()?.text.clone()); // Alter Modus: InnerType beim Wert
        }
        let array_type = array_type.unwrap_or_default();

        let zero_or_eight = self.io.read_byte()?;
        if zero_or_eight != 0 && zero_or_eight != 8 {
            return Err(SbpError::new(t(
                &format!("ArrayProperty '{name}': unerwartetes Byte {zero_or_eight} vor der Arraygröße."),
                &format!("ArrayProperty '{name}': unexpected byte {zero_or_eight} before the array size."),
            )));
        }

        let start = self.io.pos;
        let count = self.io.read_i32()?;
        if !(0..=1_000_000).contains(&count) {
            return Err(SbpError::new(t(
                &format!("ArrayProperty '{name}': Arraygröße {count} unplausibel."),
                &format!("ArrayProperty '{name}': implausible array size {count}."),
            )));
        }

        let mut values: Vec<Value> = Vec::new();

        if array_type == "StructProperty" {
            let mut struct_type = structure_sub_type;
            if struct_type.is_none() && !self.use_property_header() {
                struct_type = Some(self.read_legacy_struct_array_header(name)?);
            }
            let nested = match &struct_type {
                Some(kind) => nested_struct_types().contains(kind.as_str()),
                None => false,
            };

            if nested {
                for _ in 0..count {
                    let nested_props = self.parse_nested_properties(name)?;
                    values.push(Value::Nested(nested_props));
                }
            } else {
                self.io.seek_size(start, property_size)?;
                return Ok(PropertyEntry {
                    name: name.to_string(),
                    type_name: "ArrayProperty".to_string(),
                    sub_type: Some(format!(
                        "{}[{count}]",
                        match &struct_type {
                            Some(kind) => kind.clone(),
                            None => t("unbekannt", "unknown"),
                        }
                    )),
                    value: None,
                    name_offset: 0,
                    property_size,
                    skipped: true,
                });
            }
        } else if matches!(
            array_type.as_str(),
            "IntProperty"
                | "UInt32Property"
                | "Int64Property"
                | "ByteProperty"
                | "FloatProperty"
                | "DoubleProperty"
                | "StrProperty"
                | "EnumProperty"
                | "NameProperty"
                | "ObjectProperty"
                | "InterfaceProperty"
                | "SoftObjectProperty"
                | "BoolProperty"
        ) {
            for _ in 0..count {
                let value = match array_type.as_str() {
                    "IntProperty" => Value::I32(self.io.read_i32()?),
                    "UInt32Property" => Value::U32(self.io.read_u32()?),
                    "Int64Property" => Value::I64(self.io.read_i64()?),
                    "ByteProperty" => Value::Byte(self.io.read_byte()?),
                    "FloatProperty" => Value::F32(self.io.read_f32()?),
                    "DoubleProperty" => Value::F64(self.io.read_f64()?),
                    "StrProperty" | "EnumProperty" | "NameProperty" => Value::Str(self.io.read_fstring()?.text.clone()),
                    "ObjectProperty" | "InterfaceProperty" => Value::Object(self.read_object_ref()?),
                    "SoftObjectProperty" => Value::Object(self.read_soft_object_ref()?),
                    _ => Value::Bool(self.io.read_byte()? != 0),
                };
                values.push(value);
            }
        } else {
            self.io.seek_size(start, property_size)?;
            return Ok(PropertyEntry {
                name: name.to_string(),
                type_name: "ArrayProperty".to_string(),
                sub_type: Some(format!("{array_type}[{count}]")),
                value: None,
                name_offset: 0,
                property_size,
                skipped: true,
            });
        }

        self.check_size(name, "ArrayProperty", start, property_size, Some(size_at))?;
        Ok(PropertyEntry {
            name: name.to_string(),
            type_name: "ArrayProperty".to_string(),
            sub_type: Some(array_type),
            value: Some(Value::Items(values)),
            name_offset: 0,
            property_size,
            skipped: false,
        })
    }

    /// Alter Modus: Struct-Arrays wiederholen Namen, Typ, Größe, Flags, Subtyp und 17 Null-Bytes.
    fn read_legacy_struct_array_header(&mut self, name: &str) -> SbpResult<String> {
        self.io.expect_string(name, "ArrayProperty-StructName")?;
        self.io.expect_string("StructProperty", "ArrayProperty-InnerType")?;
        let _ = self.io.read_u32()?;
        self.io.expect_u32(0, "ArrayProperty-StructFlags")?;
        let struct_type = self.io.read_fstring()?.text.clone();
        let _ = self.io.read_bytes(17)?;
        Ok(struct_type)
    }

    fn read_struct_property(&mut self, name: &str, struct_type: Option<String>, property_size: i32, size_at: usize) -> SbpResult<PropertyEntry> {
        let mut struct_type = struct_type;

        if struct_type.is_none() {
            if self.use_property_header() {
                // Header ohne Struct-Namen: Wert nicht interpretieren, nur überspringen.
                let pos = self.io.pos;
                self.io.seek_size(pos, property_size)?;
                return Ok(PropertyEntry {
                    name: name.to_string(),
                    type_name: "StructProperty".to_string(),
                    sub_type: None,
                    value: None,
                    name_offset: 0,
                    property_size,
                    skipped: true,
                });
            }

            struct_type = Some(self.io.read_fstring()?.text.clone());
            let _ = self.io.read_u64()?;
            let _ = self.io.read_u64()?; // Struct-UUID (Alter Modus)
        }
        let struct_type = struct_type.unwrap();

        let struct_index = self.io.read_byte()?; // 0 = normal, 9 = zusätzliche uint32
        if struct_index == 9 {
            let _ = self.io.read_u32()?;
        }

        let start = self.io.pos;
        let value: Option<Value> = match struct_type.as_str() {
            "Vector" => {
                let x = self.io.read_f64()?;
                let y = self.io.read_f64()?;
                let z = self.io.read_f64()?;
                Some(Value::Vec3(Vector3d { x, y, z }))
            }
            "Vector2D" => {
                let x = self.io.read_f64()?;
                let y = self.io.read_f64()?;
                Some(Value::Vec3(Vector3d { x, y, z: 0.0 }))
            }
            "Quat" => {
                let x = self.io.read_f64()?;
                let y = self.io.read_f64()?;
                let z = self.io.read_f64()?;
                let w = self.io.read_f64()?;
                Some(Value::Vec4(Vector4d { x, y, z, w }))
            }
            "LinearColor" => {
                let x = self.io.read_f32()? as f64;
                let y = self.io.read_f32()? as f64;
                let z = self.io.read_f32()? as f64;
                let w = self.io.read_f32()? as f64;
                Some(Value::Vec4(Vector4d { x, y, z, w }))
            }
            "Box" => {
                let _ = self.io.read_f64()?;
                let _ = self.io.read_f64()?;
                let _ = self.io.read_f64()?;
                let _ = self.io.read_f64()?;
                let _ = self.io.read_f64()?;
                let _ = self.io.read_f64()?;
                let _ = self.io.read_byte()?;
                None
            }
            "FluidBox" => Some(Value::F32(self.io.read_f32()?)),
            "DateTime" => Some(Value::I64(self.io.read_i64()?)),
            "Guid" => {
                let _ = self.io.read_u64()?;
                let _ = self.io.read_u64()?;
                None
            }
            "RailroadTrackPosition" => {
                let _ = self.read_object_ref()?;
                let _ = self.io.read_f32()?;
                let _ = self.io.read_f32()?;
                None
            }
            "InventoryItem" => Some(self.read_inventory_item()?),
            "SplinePointData" => {
                let props = self.parse_nested_properties(name)?;
                Some(Value::Spline(read_spline_point(&props)))
            }
            other => {
                if nested_struct_types().contains(other) {
                    let props = self.parse_nested_properties(name)?;
                    Some(Value::Nested(props))
                } else {
                    self.io.seek_size(start, property_size)?;
                    return Ok(PropertyEntry {
                        name: name.to_string(),
                        type_name: "StructProperty".to_string(),
                        sub_type: Some(struct_type),
                        value: None,
                        name_offset: 0,
                        property_size,
                        skipped: true,
                    });
                }
            }
        };

        self.check_size(name, "StructProperty", start, property_size, Some(size_at))?;
        Ok(PropertyEntry {
            name: name.to_string(),
            type_name: "StructProperty".to_string(),
            sub_type: Some(struct_type),
            value,
            name_offset: 0,
            property_size,
            skipped: false,
        })
    }

    fn parse_nested_properties(&mut self, context: &str) -> SbpResult<Vec<PropertyEntry>> {
        let first = self.properties.len();
        self.parse_properties(&t(&format!("{context} (verschachtelt)"), &format!("{context} (nested)")))?;
        Ok(self.properties.drain(first..).collect())
    }

    fn read_inventory_item(&mut self) -> SbpResult<Value> {
        self.io.expect_u32(0, &t("InventoryItem-Leerstand", "InventoryItem empty slot"))?;
        let item_name = self.io.read_fstring()?.text.clone();

        let has_properties = self.io.read_u32()?;
        if has_properties == 0 {
            // Leeres Inventar: das Spiel schreibt nur den Item-Namen als Wert.
            return Ok(Value::Str(item_name));
        }

        self.io.expect_u32(0, &t("InventoryItem-Levelpfad", "InventoryItem level path"))?;
        let type_path = self.io.read_fstring()?.text.clone();
        let item_property_size = self.io.read_i32()?;
        let start = self.io.pos;
        let item_props = self.parse_nested_properties(&format!("InventoryItem {item_name}"))?;
        self.check_size("InventoryItem", "StructProperty", start, item_property_size, Some(start - 4))?;
        Ok(Value::Inventory(InventoryItem { item_name, type_path, properties: item_props }))
    }

    fn read_set_property(&mut self, name: &str, set_type: Option<String>, property_size: i32, size_at: usize) -> SbpResult<PropertyEntry> {
        let mut set_type = set_type;
        if set_type.is_none() && !self.use_property_header() {
            set_type = Some(self.io.read_fstring()?.text.clone()); // Alter Modus: Set-Typ beim Wert
        }

        let set_type = match set_type {
            Some(kind) => kind,
            None => {
                let pos = self.io.pos;
                self.io.seek_size(pos, property_size)?;
                return Ok(PropertyEntry {
                    name: name.to_string(),
                    type_name: "SetProperty".to_string(),
                    sub_type: None,
                    value: None,
                    name_offset: 0,
                    property_size,
                    skipped: true,
                });
            }
        };

        let _ = self.io.read_byte()?;
        let start = self.io.pos;

        self.io.expect_u32(0, &format!("SetProperty '{name}' ModeType"))?;
        let count = self.io.read_i32()?;

        let mut values: Vec<Value> = Vec::new();
        for _ in 0..count {
            let value = match set_type.as_str() {
                "UInt32Property" => Value::U32(self.io.read_u32()?),
                "StructProperty" => {
                    let low = self.io.read_u64()?;
                    let high = self.io.read_u64()?;
                    Value::Pair([low, high])
                }
                "ObjectProperty" => Value::Object(self.read_object_ref()?),
                _ => {
                    return Err(SbpError::new(t(
                        &format!("SetProperty '{name}': Set-Typ '{set_type}' wird nicht unterstützt."),
                        &format!("SetProperty '{name}': set type '{set_type}' is not supported."),
                    )))
                }
            };
            values.push(value);
        }

        self.check_size(name, "SetProperty", start, property_size, Some(size_at))?;
        Ok(PropertyEntry {
            name: name.to_string(),
            type_name: "SetProperty".to_string(),
            sub_type: Some(set_type),
            value: Some(Value::Items(values)),
            name_offset: 0,
            property_size,
            skipped: false,
        })
    }

    fn read_map_property(
        &mut self,
        name: &str,
        key_type: Option<String>,
        value_type: Option<String>,
        property_size: i32,
        size_at: usize,
    ) -> SbpResult<PropertyEntry> {
        let (key_type, value_type) = match (key_type, value_type) {
            (Some(key), Some(value)) => (key, value),
            _ => (self.io.read_fstring()?.text.clone(), self.io.read_fstring()?.text.clone()),
        };

        let _ = self.io.read_byte()?;
        let start = self.io.pos;

        self.io.expect_u32(0, &format!("MapProperty '{name}' ModeType"))?;
        let count = self.io.read_i32()?;

        if value_type == "StructProperty" {
            self.io.seek_size(start, property_size)?;
            return Ok(PropertyEntry {
                name: name.to_string(),
                type_name: "MapProperty".to_string(),
                sub_type: Some(format!("{key_type} -> {value_type}")),
                value: None,
                name_offset: 0,
                property_size,
                skipped: true,
            });
        }

        let mut entries: Vec<(Value, Value)> = Vec::new();
        for _ in 0..count {
            let key = match key_type.as_str() {
                "IntProperty" => Value::I32(self.io.read_i32()?),
                "NameProperty" | "StrProperty" | "EnumProperty" => Value::Str(self.io.read_fstring()?.text.clone()),
                "ObjectProperty" => Value::Object(self.read_object_ref()?),
                "StructProperty" => {
                    let a = self.io.read_i32()?;
                    let b = self.io.read_i32()?;
                    let c = self.io.read_i32()?;
                    Value::Triple([a, b, c])
                }
                _ => {
                    return Err(SbpError::new(t(
                        &format!("MapProperty '{name}': KeyType '{key_type}' wird nicht unterstützt."),
                        &format!("MapProperty '{name}': KeyType '{key_type}' is not supported."),
                    )))
                }
            };

            let value = match value_type.as_str() {
                "IntProperty" => Value::I32(self.io.read_i32()?),
                "Int64Property" => Value::I64(self.io.read_i64()?),
                "ByteProperty" => Value::Byte(self.io.read_byte()?),
                "DoubleProperty" => Value::F64(self.io.read_f64()?),
                "ObjectProperty" => Value::Object(self.read_object_ref()?),
                _ => {
                    return Err(SbpError::new(t(
                        &format!("MapProperty '{name}': ValueType '{value_type}' wird nicht unterstützt."),
                        &format!("MapProperty '{name}': ValueType '{value_type}' is not supported."),
                    )))
                }
            };

            entries.push((key, value));
        }

        self.check_size(name, "MapProperty", start, property_size, Some(size_at))?;
        Ok(PropertyEntry {
            name: name.to_string(),
            type_name: "MapProperty".to_string(),
            sub_type: Some(format!("{key_type} -> {value_type}")),
            value: Some(Value::Map(entries)),
            name_offset: 0,
            property_size,
            skipped: false,
        })
    }

    fn check_size(&mut self, name: &str, type_name: &str, start: usize, property_size: i32, size_at: Option<usize>) -> SbpResult<()> {
        if self.io.pos as i64 - start as i64 != property_size as i64 {
            return Err(SbpError::new(t(
                &format!(
                    "{type_name} '{name}': deklarierte Größe {property_size}, gelesen {} Bytes (Offset {start}).",
                    self.io.pos as i64 - start as i64
                ),
                &format!(
                    "{type_name} '{name}': declared size {property_size}, read {} bytes (offset {start}).",
                    self.io.pos as i64 - start as i64
                ),
            )));
        }

        // Passt die Größe: das Feld darf geändert werden, wenn sein Inhalt länger oder kürzer wird.
        if let Some(offset) = size_at {
            self.size_fields.push(SizeField { offset, start, size: property_size });
        }
        Ok(())
    }

    fn read_package_name(&mut self) -> SbpResult<()> {
        if self.io.read_u32()? == 0 {
            return Ok(());
        }

        let _ = self.io.read_fstring()?;
        if self.io.read_u32()? == 0 {
            return Ok(());
        }

        let _ = self.io.read_fstring()?;
        let _ = self.io.read_fstring()?;
        Ok(())
    }

    fn read_object_ref(&mut self) -> SbpResult<ObjectRef> {
        let level_name = self.io.read_fstring()?.text.clone();
        let path_name = self.io.read_fstring()?.text.clone();
        Ok(ObjectRef { level_name, path_name })
    }

    fn read_soft_object_ref(&mut self) -> SbpResult<ObjectRef> {
        let reference = self.read_object_ref()?;
        let _ = self.io.read_u32()?;
        Ok(reference)
    }

    // ------------------------------------------------------------- Zugriff

    pub fn find(&self, name: &str) -> Option<&PropertyEntry> {
        self.properties.iter().find(|entry| entry.name == name)
    }

    /// Splinepunkte eines Förderbandes (leer, wenn das Objekt keine SplineData hat).
    pub fn spline_points(&self) -> Vec<SplinePoint> {
        let mut points = Vec::new();
        if let Some(entry) = self.find("mSplineData") {
            if let Some(Value::Items(items)) = &entry.value {
                for item in items {
                    if let Value::Nested(props) = item {
                        points.push(read_spline_point(props));
                    }
                }
            }
        }
        points
    }

    pub fn cached_length(&self) -> Option<f32> {
        match self.find("mCachedLength") {
            Some(entry) => match &entry.value {
                Some(Value::F32(value)) => Some(*value),
                _ => None,
            },
            None => None,
        }
    }

    pub fn vector_at(props: &[PropertyEntry], name: &str) -> Vector3d {
        for entry in props {
            if entry.name == name {
                if let Some(Value::Vec3(vector)) = &entry.value {
                    return *vector;
                }
            }
        }
        Vector3d::default()
    }
}

fn read_spline_point(props: &[PropertyEntry]) -> SplinePoint {
    SplinePoint {
        location: ObjectBody::vector_at(props, "Location"),
        arrive_tangent: ObjectBody::vector_at(props, "ArriveTangent"),
        leave_tangent: ObjectBody::vector_at(props, "LeaveTangent"),
    }
}

/// Liest einen skalartypisierten Wert aus dem Buffer (für `read_guid_value`).
pub trait ReadValue: Sized {
    fn read(io: &mut BinIn<'_>) -> SbpResult<Self>;
}

impl ReadValue for u8 {
    fn read(io: &mut BinIn<'_>) -> SbpResult<u8> {
        io.read_byte()
    }
}

impl ReadValue for i32 {
    fn read(io: &mut BinIn<'_>) -> SbpResult<i32> {
        io.read_i32()
    }
}

impl ReadValue for u32 {
    fn read(io: &mut BinIn<'_>) -> SbpResult<u32> {
        io.read_u32()
    }
}

impl ReadValue for i64 {
    fn read(io: &mut BinIn<'_>) -> SbpResult<i64> {
        io.read_i64()
    }
}

impl ReadValue for f32 {
    fn read(io: &mut BinIn<'_>) -> SbpResult<f32> {
        io.read_f32()
    }
}

impl ReadValue for f64 {
    fn read(io: &mut BinIn<'_>) -> SbpResult<f64> {
        io.read_f64()
    }
}
