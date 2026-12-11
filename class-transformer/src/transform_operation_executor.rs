use crate::{
    enums::TransformationType,
    interfaces::{ClassTransformOptions, Strategy, TransformFnParams},
    storage::withDefaultMetadataStorage,
};
use serde_json::{Map, Value};

pub struct TransformOperationExecutor {
    transformationType: TransformationType,
    options: ClassTransformOptions,
}

impl TransformOperationExecutor {
    pub fn new(transformationType: TransformationType, options: ClassTransformOptions) -> Self {
        Self {
            transformationType,
            options,
        }
    }

    pub fn transform(
        &self,
        source: Option<Value>,
        value: Value,
        targetType: Option<&str>,
        _arrayType: Option<&str>,
        isMap: bool,
        level: usize,
    ) -> Value {
        match value {
            Value::Array(items) => Value::Array(
                items
                    .into_iter()
                    .enumerate()
                    .map(|(index, item)| {
                        let sub_source = source.as_ref().and_then(|src| src.get(index)).cloned();
                        self.transform(sub_source, item, targetType, None, false, level + 1)
                    })
                    .collect(),
            ),
            Value::Object(object) => self.transformObject(source, object, targetType, isMap, level),
            primitive => primitive,
        }
    }

    fn transformObject(
        &self,
        source: Option<Value>,
        object: Map<String, Value>,
        targetType: Option<&str>,
        isMap: bool,
        level: usize,
    ) -> Value {
        let keys = self.getKeys(targetType, &object, isMap);
        let mut new_value = source
            .and_then(|value| value.as_object().cloned())
            .unwrap_or_default();

        for key in keys {
            if key == "__proto__" || key == "constructor" {
                continue;
            }

            let (value_key, new_value_key, property_name) = self.resolveNames(targetType, &key);
            let sub_value = object.get(&value_key).cloned().unwrap_or(Value::Null);
            let sub_source = new_value.get(&value_key).cloned();
            let type_name = self.findType(targetType, &property_name);

            let transform_key = if self.transformationType == TransformationType::PLAIN_TO_CLASS {
                new_value_key.clone()
            } else {
                key.clone()
            };

            let final_value = if self.transformationType == TransformationType::CLASS_TO_PLAIN {
                let original = object
                    .get(&transform_key)
                    .cloned()
                    .unwrap_or_else(|| sub_value.clone());
                let transformed = self.applyCustomTransformations(
                    original.clone(),
                    targetType,
                    &transform_key,
                    Value::Object(object.clone()),
                );
                let selected = if transformed == original {
                    sub_value
                } else {
                    transformed
                };
                self.transform(
                    sub_source,
                    selected,
                    type_name.as_deref(),
                    None,
                    false,
                    level + 1,
                )
            } else if sub_value.is_null() && self.options.exposeDefaultValues {
                targetType
                    .and_then(|target| {
                        withDefaultMetadataStorage(|storage| {
                            storage
                                .findTypeMetadata(target, &property_name)
                                .and_then(|metadata| metadata.defaultValue)
                        })
                    })
                    .unwrap_or(Value::Null)
            } else {
                let transformed = self.transform(
                    sub_source,
                    sub_value,
                    type_name.as_deref(),
                    None,
                    false,
                    level + 1,
                );
                self.applyCustomTransformations(
                    transformed,
                    targetType,
                    &transform_key,
                    Value::Object(object.clone()),
                )
            };

            if !final_value.is_null() || self.options.exposeUnsetFields {
                new_value.insert(new_value_key, final_value);
            }
        }

        Value::Object(new_value)
    }

    fn resolveNames(&self, targetType: Option<&str>, key: &str) -> (String, String, String) {
        let mut new_value_key = key.to_string();
        let mut property_name = key.to_string();
        if !self.options.ignoreDecorators {
            if let Some(target) = targetType {
                if self.transformationType == TransformationType::PLAIN_TO_CLASS {
                    if let Some(expose) = withDefaultMetadataStorage(|storage| {
                        storage.findExposeMetadataByCustomName(target, key)
                    }) {
                        if let Some(property) = expose.propertyName {
                            property_name = property.clone();
                            new_value_key = property;
                        }
                    }
                } else if let Some(expose) =
                    withDefaultMetadataStorage(|storage| storage.findExposeMetadata(target, key))
                {
                    if let Some(name) = expose.options.name {
                        new_value_key = name;
                    }
                }
            }
        }
        (key.to_string(), new_value_key, property_name)
    }

    fn findType(&self, targetType: Option<&str>, propertyName: &str) -> Option<String> {
        targetType.and_then(|target| {
            withDefaultMetadataStorage(|storage| {
                storage
                    .findTypeMetadata(target, propertyName)
                    .and_then(|metadata| {
                        metadata
                            .typeFunction
                            .map(|f| f(None))
                            .or(metadata.reflectedType)
                    })
            })
        })
    }

    fn applyCustomTransformations(
        &self,
        mut value: Value,
        target: Option<&str>,
        key: &str,
        obj: Value,
    ) -> Value {
        let Some(target) = target else {
            return value;
        };
        let mut metadatas = withDefaultMetadataStorage(|storage| {
            storage.findTransformMetadatas(target, key, self.transformationType)
        });

        if let Some(version) = self.options.version {
            metadatas.retain(|metadata| {
                let since_ok = metadata
                    .options
                    .since
                    .map(|since| version >= since)
                    .unwrap_or(true);
                let until_ok = metadata
                    .options
                    .until
                    .map(|until| version < until)
                    .unwrap_or(true);
                since_ok && until_ok
            });
        }

        if let Some(option_groups) = &self.options.groups {
            if !option_groups.is_empty() {
                metadatas.retain(|metadata| {
                    metadata
                        .options
                        .groups
                        .as_ref()
                        .map(|groups| groups.iter().any(|group| option_groups.contains(group)))
                        .unwrap_or(true)
                });
            }
        } else {
            metadatas.retain(|metadata| {
                metadata
                    .options
                    .groups
                    .as_ref()
                    .map(Vec::is_empty)
                    .unwrap_or(true)
            });
        }

        for metadata in metadatas {
            value = (metadata.transformFn)(TransformFnParams {
                value,
                key: key.to_string(),
                obj: obj.clone(),
                r#type: self.transformationType,
                options: self.options.clone(),
            });
        }

        value
    }

    fn getKeys(
        &self,
        target: Option<&str>,
        object: &Map<String, Value>,
        isMap: bool,
    ) -> Vec<String> {
        let mut strategy = target
            .map(|target| withDefaultMetadataStorage(|storage| storage.getStrategy(target)))
            .unwrap_or("none");
        if strategy == "none" {
            strategy = match self.options.strategy.unwrap_or(Strategy::exposeAll) {
                Strategy::excludeAll => "excludeAll",
                Strategy::exposeAll => "exposeAll",
            };
        }

        let mut keys = if strategy == "exposeAll" || isMap {
            object.keys().cloned().collect::<Vec<_>>()
        } else {
            Vec::new()
        };

        if isMap {
            return keys;
        }

        if let Some(target) = target {
            if self.options.ignoreDecorators && self.options.excludeExtraneousValues {
                let exposed = withDefaultMetadataStorage(|storage| {
                    storage.getExposedProperties(target, self.transformationType)
                });
                let excluded = withDefaultMetadataStorage(|storage| {
                    storage.getExcludedProperties(target, self.transformationType)
                });
                keys = exposed.into_iter().chain(excluded).collect();
            }

            if !self.options.ignoreDecorators {
                let mut exposed = withDefaultMetadataStorage(|storage| {
                    storage.getExposedProperties(target, self.transformationType)
                });
                if self.transformationType == TransformationType::PLAIN_TO_CLASS {
                    exposed = exposed
                        .into_iter()
                        .map(|key| {
                            withDefaultMetadataStorage(|storage| {
                                storage.findExposeMetadata(target, &key)
                            })
                            .and_then(|metadata| metadata.options.name)
                            .unwrap_or(key)
                        })
                        .collect();
                }
                if self.options.excludeExtraneousValues {
                    keys = exposed;
                } else {
                    keys.extend(exposed);
                }

                let excluded = withDefaultMetadataStorage(|storage| {
                    storage.getExcludedProperties(target, self.transformationType)
                });
                keys.retain(|key| !excluded.contains(key));

                if let Some(version) = self.options.version {
                    keys.retain(|key| {
                        withDefaultMetadataStorage(|storage| {
                            storage.findExposeMetadata(target, key)
                        })
                        .map(|metadata| {
                            let since_ok = metadata
                                .options
                                .since
                                .map(|since| version >= since)
                                .unwrap_or(true);
                            let until_ok = metadata
                                .options
                                .until
                                .map(|until| version < until)
                                .unwrap_or(true);
                            since_ok && until_ok
                        })
                        .unwrap_or(true)
                    });
                }

                if let Some(option_groups) = &self.options.groups {
                    if !option_groups.is_empty() {
                        keys.retain(|key| {
                            withDefaultMetadataStorage(|storage| {
                                storage.findExposeMetadata(target, key)
                            })
                            .map(|metadata| {
                                metadata
                                    .options
                                    .groups
                                    .as_ref()
                                    .map(|groups| {
                                        groups.iter().any(|group| option_groups.contains(group))
                                    })
                                    .unwrap_or(true)
                            })
                            .unwrap_or(true)
                        });
                    }
                } else {
                    keys.retain(|key| {
                        withDefaultMetadataStorage(|storage| {
                            storage.findExposeMetadata(target, key)
                        })
                        .map(|metadata| {
                            metadata
                                .options
                                .groups
                                .as_ref()
                                .map(Vec::is_empty)
                                .unwrap_or(true)
                        })
                        .unwrap_or(true)
                    });
                }
            }
        }

        if let Some(prefixes) = &self.options.excludePrefixes {
            keys.retain(|key| prefixes.iter().all(|prefix| !key.starts_with(prefix)));
        }

        let mut unique = Vec::new();
        for key in keys {
            if !unique.contains(&key) {
                unique.push(key);
            }
        }
        unique
    }
}
