use crate::{
    enums::TransformationType,
    interfaces::{ExcludeMetadata, ExposeMetadata, TransformMetadata, TypeMetadata},
};
use indexmap::IndexMap;

#[derive(Clone, Default)]
pub struct MetadataStorage {
    type_metadatas: IndexMap<String, IndexMap<String, TypeMetadata>>,
    transform_metadatas: IndexMap<String, IndexMap<String, Vec<TransformMetadata>>>,
    expose_metadatas: IndexMap<String, IndexMap<Option<String>, ExposeMetadata>>,
    exclude_metadatas: IndexMap<String, IndexMap<Option<String>, ExcludeMetadata>>,
    ancestors_map: IndexMap<String, Vec<String>>,
}

impl MetadataStorage {
    pub fn addTypeMetadata(&mut self, metadata: TypeMetadata) {
        self.type_metadatas
            .entry(metadata.target.clone())
            .or_default()
            .insert(metadata.propertyName.clone(), metadata);
    }

    pub fn addTransformMetadata(&mut self, metadata: TransformMetadata) {
        self.transform_metadatas
            .entry(metadata.target.clone())
            .or_default()
            .entry(metadata.propertyName.clone())
            .or_default()
            .push(metadata);
    }

    pub fn addExposeMetadata(&mut self, metadata: ExposeMetadata) {
        self.expose_metadatas
            .entry(metadata.target.clone())
            .or_default()
            .insert(metadata.propertyName.clone(), metadata);
    }

    pub fn addExcludeMetadata(&mut self, metadata: ExcludeMetadata) {
        self.exclude_metadatas
            .entry(metadata.target.clone())
            .or_default()
            .insert(metadata.propertyName.clone(), metadata);
    }

    pub fn addAncestor(&mut self, target: impl Into<String>, ancestor: impl Into<String>) {
        self.ancestors_map
            .entry(target.into())
            .or_default()
            .push(ancestor.into());
    }

    pub fn findTransformMetadatas(
        &self,
        target: &str,
        propertyName: &str,
        transformationType: TransformationType,
    ) -> Vec<TransformMetadata> {
        self.findTransformMetadataList(target, propertyName)
            .into_iter()
            .filter(|metadata| {
                let options = &metadata.options;
                if options.toClassOnly && options.toPlainOnly {
                    true
                } else if options.toClassOnly {
                    matches!(
                        transformationType,
                        TransformationType::CLASS_TO_CLASS | TransformationType::PLAIN_TO_CLASS
                    )
                } else if options.toPlainOnly {
                    transformationType == TransformationType::CLASS_TO_PLAIN
                } else {
                    true
                }
            })
            .collect()
    }

    pub fn findExcludeMetadata(&self, target: &str, propertyName: &str) -> Option<ExcludeMetadata> {
        self.findMetadata(
            &self.exclude_metadatas,
            target,
            Some(propertyName.to_string()),
        )
    }

    pub fn findExposeMetadata(&self, target: &str, propertyName: &str) -> Option<ExposeMetadata> {
        self.findMetadata(
            &self.expose_metadatas,
            target,
            Some(propertyName.to_string()),
        )
    }

    pub fn findExposeMetadataByCustomName(
        &self,
        target: &str,
        name: &str,
    ) -> Option<ExposeMetadata> {
        self.getExposedMetadatas(target)
            .into_iter()
            .find(|metadata| metadata.options.name.as_deref() == Some(name))
    }

    pub fn findTypeMetadata(&self, target: &str, propertyName: &str) -> Option<TypeMetadata> {
        self.findTypeMetadataInner(target, propertyName)
    }

    pub fn getStrategy(&self, target: &str) -> &'static str {
        let exclude = self
            .exclude_metadatas
            .get(target)
            .and_then(|map| map.get(&None));
        let expose = self
            .expose_metadatas
            .get(target)
            .and_then(|map| map.get(&None));
        match (exclude.is_some(), expose.is_some()) {
            (true, false) => "excludeAll",
            (false, true) => "exposeAll",
            _ => "none",
        }
    }

    pub fn getExposedMetadatas(&self, target: &str) -> Vec<ExposeMetadata> {
        self.getMetadata(&self.expose_metadatas, target)
    }

    pub fn getExcludedMetadatas(&self, target: &str) -> Vec<ExcludeMetadata> {
        self.getMetadata(&self.exclude_metadatas, target)
    }

    pub fn getExposedProperties(
        &self,
        target: &str,
        transformationType: TransformationType,
    ) -> Vec<String> {
        self.getExposedMetadatas(target)
            .into_iter()
            .filter(|metadata| {
                metadata_matches(
                    metadata.options.toClassOnly,
                    metadata.options.toPlainOnly,
                    transformationType,
                )
            })
            .filter_map(|metadata| metadata.propertyName)
            .collect()
    }

    pub fn getExcludedProperties(
        &self,
        target: &str,
        transformationType: TransformationType,
    ) -> Vec<String> {
        self.getExcludedMetadatas(target)
            .into_iter()
            .filter(|metadata| {
                metadata_matches(
                    metadata.options.toClassOnly,
                    metadata.options.toPlainOnly,
                    transformationType,
                )
            })
            .filter_map(|metadata| metadata.propertyName)
            .collect()
    }

    pub fn clear(&mut self) {
        self.type_metadatas.clear();
        self.transform_metadatas.clear();
        self.expose_metadatas.clear();
        self.exclude_metadatas.clear();
        self.ancestors_map.clear();
    }

    fn getAncestors(&self, target: &str) -> Vec<String> {
        self.ancestors_map.get(target).cloned().unwrap_or_default()
    }

    fn getMetadata<T: Clone>(
        &self,
        metadatas: &IndexMap<String, IndexMap<Option<String>, T>>,
        target: &str,
    ) -> Vec<T> {
        let mut result = Vec::new();
        for ancestor in self.getAncestors(target) {
            if let Some(map) = metadatas.get(&ancestor) {
                result.extend(
                    map.iter()
                        .filter(|(key, _)| key.is_some())
                        .map(|(_, value)| value.clone()),
                );
            }
        }
        if let Some(map) = metadatas.get(target) {
            result.extend(
                map.iter()
                    .filter(|(key, _)| key.is_some())
                    .map(|(_, value)| value.clone()),
            );
        }
        result
    }

    fn findMetadata<T: Clone>(
        &self,
        metadatas: &IndexMap<String, IndexMap<Option<String>, T>>,
        target: &str,
        propertyName: Option<String>,
    ) -> Option<T> {
        if let Some(metadata) = metadatas.get(target).and_then(|map| map.get(&propertyName)) {
            return Some(metadata.clone());
        }
        for ancestor in self.getAncestors(target) {
            if let Some(metadata) = metadatas
                .get(&ancestor)
                .and_then(|map| map.get(&propertyName))
            {
                return Some(metadata.clone());
            }
        }
        None
    }

    fn findTypeMetadataInner(&self, target: &str, propertyName: &str) -> Option<TypeMetadata> {
        if let Some(metadata) = self
            .type_metadatas
            .get(target)
            .and_then(|map| map.get(propertyName))
        {
            return Some(metadata.clone());
        }
        for ancestor in self.getAncestors(target) {
            if let Some(metadata) = self
                .type_metadatas
                .get(&ancestor)
                .and_then(|map| map.get(propertyName))
            {
                return Some(metadata.clone());
            }
        }
        None
    }

    fn findTransformMetadataList(
        &self,
        target: &str,
        propertyName: &str,
    ) -> Vec<TransformMetadata> {
        let mut result = Vec::new();
        for ancestor in self.getAncestors(target).into_iter().rev() {
            if let Some(items) = self
                .transform_metadatas
                .get(&ancestor)
                .and_then(|map| map.get(propertyName))
            {
                result.extend(items.iter().rev().cloned());
            }
        }
        if let Some(items) = self
            .transform_metadatas
            .get(target)
            .and_then(|map| map.get(propertyName))
        {
            result.extend(items.iter().rev().cloned());
        }
        result
    }
}

fn metadata_matches(
    toClassOnly: bool,
    toPlainOnly: bool,
    transformationType: TransformationType,
) -> bool {
    if toClassOnly && toPlainOnly {
        true
    } else if toClassOnly {
        matches!(
            transformationType,
            TransformationType::CLASS_TO_CLASS | TransformationType::PLAIN_TO_CLASS
        )
    } else if toPlainOnly {
        transformationType == TransformationType::CLASS_TO_PLAIN
    } else {
        true
    }
}
