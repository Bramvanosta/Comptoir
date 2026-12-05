//! When a price grows old, a preference of the station kept by the shell in the folder of the
//! data: 90 days before any is set, a number of days typed kept and read back, another text
//! refused on its field, nothing kept then.

use comptoir_lib::commands::{read_old_price_setting_inner, set_old_price_after_inner};
use comptoir_lib::contract::{ErrorDto, InvalidInput, OldPriceSetting};
use tempfile::TempDir;

#[test]
fn rc5_e_a_price_grows_old_after_90_days_until_another_number_of_days_is_set_and_read_back() {
    let data = TempDir::new().expect("a data folder");

    assert_eq!(
        read_old_price_setting_inner(data.path()),
        Ok(OldPriceSetting { days: 90 })
    );
    assert_eq!(
        set_old_price_after_inner(data.path(), " 30 "),
        Ok(OldPriceSetting { days: 30 })
    );
    assert_eq!(
        read_old_price_setting_inner(data.path()),
        Ok(OldPriceSetting { days: 30 })
    );
}

#[test]
fn rc5_e_a_number_of_days_that_is_not_a_whole_number_from_1_to_3650_is_refused_on_its_field_and_nothing_is_kept()
 {
    let data = TempDir::new().expect("a data folder");
    set_old_price_after_inner(data.path(), "45").expect("the days kept");

    for typed in ["0", "3651", "12,5", "", "Example: trois mois"] {
        assert_eq!(
            set_old_price_after_inner(data.path(), typed),
            Err(ErrorDto::InvalidInput {
                message: "The number of days is a whole number from 1 to 3650.".to_string(),
                data: InvalidInput {
                    field: "days".to_string(),
                    reason: None,
                },
            }),
            "{typed}"
        );
    }
    assert_eq!(
        read_old_price_setting_inner(data.path()),
        Ok(OldPriceSetting { days: 45 })
    );
}
