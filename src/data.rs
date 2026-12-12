use crate::model::Product;
use crate::configuration::Settings;

// Best Buy prototype catalog: 10 electronics products in 5 categories, prices in CAD.
// The category is the first word of each description ("Laptops: ...") so the store pages
// and the analytics product table can both group by it without changing the Product model.
pub fn fetch_products(_settings: &Settings) -> Vec<Product> {
    vec![
        Product {
            id: 1,
            name: "Aurora 15 Laptop (16GB RAM, 512GB SSD)".to_string(),
            price: 1099.99,
            description: "Laptops: A 15.6-inch everyday laptop with a full HD display, 16GB of memory, a 512GB SSD and all-day battery life for school and work.".to_string(),
            image: "/laptop.svg".to_string()
        },
        Product {
            id: 2,
            name: "Aurora 14 Ultrabook (32GB RAM, 1TB SSD)".to_string(),
            price: 1749.99,
            description: "Laptops: A thin and light 14-inch OLED ultrabook with 32GB of memory and a 1TB SSD for creators and power users.".to_string(),
            image: "/ultrabook.svg".to_string()
        },
        Product {
            id: 3,
            name: "Nova X 128GB Smartphone (Unlocked)".to_string(),
            price: 899.99,
            description: "Phones: An unlocked 6.1-inch smartphone with a triple-lens camera, 5G and 128GB of storage.".to_string(),
            image: "/phone.svg".to_string()
        },
        Product {
            id: 4,
            name: "Nova Lite 64GB Smartphone (Unlocked)".to_string(),
            price: 349.99,
            description: "Phones: An affordable unlocked smartphone with a 6.5-inch display, 5G and 64GB of storage.".to_string(),
            image: "/phone-lite.svg".to_string()
        },
        Product {
            id: 5,
            name: "Vista 55\" 4K UHD Smart TV".to_string(),
            price: 649.99,
            description: "TVs: A 55-inch 4K UHD smart TV with HDR, built-in streaming apps and three HDMI ports.".to_string(),
            image: "/tv.svg".to_string()
        },
        Product {
            id: 6,
            name: "Vista 65\" QLED 4K Smart TV".to_string(),
            price: 1299.99,
            description: "TVs: A 65-inch QLED 4K smart TV with a 120Hz panel for sports and gaming.".to_string(),
            image: "/tv-large.svg".to_string()
        },
        Product {
            id: 7,
            name: "Echo Pro Noise-Cancelling Headphones".to_string(),
            price: 379.99,
            description: "Audio: Wireless over-ear headphones with active noise cancelling and 30 hours of battery life.".to_string(),
            image: "/headphones.svg".to_string()
        },
        Product {
            id: 8,
            name: "Echo Buds True Wireless Earbuds".to_string(),
            price: 149.99,
            description: "Audio: Compact true wireless earbuds with a charging case and water resistance for workouts.".to_string(),
            image: "/earbuds.svg".to_string()
        },
        Product {
            id: 9,
            name: "Pulse 5 Gaming Console (1TB)".to_string(),
            price: 649.99,
            description: "Gaming: A current-generation gaming console with a 1TB SSD, 4K output and one wireless controller.".to_string(),
            image: "/console.svg".to_string()
        },
        Product {
            id: 10,
            name: "Pulse Wireless Controller".to_string(),
            price: 89.99,
            description: "Gaming: An extra wireless controller with haptic feedback and a built-in rechargeable battery.".to_string(),
            image: "/controller.svg".to_string()
        }
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn catalog() -> Vec<Product> {
        fetch_products(&Settings::new())
    }

    #[test]
    fn catalog_has_ten_products_with_ids_one_to_ten() {
        let ids: Vec<i32> = catalog().iter().map(|p| p.id).collect();
        assert_eq!(ids, (1..=10).collect::<Vec<i32>>());
    }

    #[test]
    fn product_ids_and_names_are_unique() {
        let products = catalog();
        let ids: HashSet<i32> = products.iter().map(|p| p.id).collect();
        let names: HashSet<&String> = products.iter().map(|p| &p.name).collect();
        assert_eq!(ids.len(), products.len());
        assert_eq!(names.len(), products.len());
    }

    #[test]
    fn every_product_has_a_positive_price_an_image_and_a_category() {
        let categories = ["Laptops", "Phones", "TVs", "Audio", "Gaming"];
        for p in catalog() {
            assert!(p.price > 0.0, "{} has no price", p.name);
            assert!(p.image.starts_with('/'), "{} has no image path", p.name);
            let category = p.description.split(':').next().unwrap();
            assert!(categories.contains(&category), "{} has unknown category {}", p.name, category);
        }
    }
}
