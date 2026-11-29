// Make the models module public and accessible
mod models;

use std::sync::Arc;

use self::models::*;
use crate::Entity;
// use crate::Query; <-- unused by the code
use crate::executor::UpdateData;
use crate::sql::collect_bind_values;
use crate::sql::compile_expression;
use crate::value::BindValue;

#[test]
fn user_query_is_generic() {
    let query = TestUser::find().where_(TestUser::name.eq("Fakhir"));
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT id, name FROM users WHERE name = $1");
}
#[test]
fn post_query_is_generic() {
    let query = TestPost::find().where_(TestPost::title.eq("Rust"));
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT id, title, user_id FROM posts WHERE title = $1");
}

#[test]
fn integer_field_is_typed() {
    let query = TestUser::find().where_(TestUser::id.eq(10));
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT id, name FROM users WHERE id = $1");
}

#[test]
fn condition_belongs_to_entity() {
    let condition = TestUser::name.eq("Fakhir");
    let query = TestUser::find().where_(condition);
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT id, name FROM users WHERE name = $1");
}
#[test]
fn not_eq_operator_works() {
    let query = TestUser::find().where_(TestUser::id.not_eq(10));
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT id, name FROM users WHERE id <> $1");
}

#[test]
fn gt_operator_works() {
    let query = TestUser::find().where_(TestUser::id.gt(10));
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT id, name FROM users WHERE id > $1");
}

#[test]
fn gte_operator_works() {
    let query = TestUser::find().where_(TestUser::id.gte(10));
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT id, name FROM users WHERE id >= $1");
}

#[test]
fn lt_operator_works() {
    let query = TestUser::find().where_(TestUser::id.lt(10));
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT id, name FROM users WHERE id < $1");
}

#[test]
fn lte_operator_works() {
    let query = TestUser::find().where_(TestUser::id.lte(10));
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT id, name FROM users WHERE id <= $1");
}
#[test]
fn and_condition_works() {
    let condition = TestUser::id.gt(10).and(TestUser::name.eq("Fakhir"));
    let mut next_placeholder = 1;
    let sql = compile_expression(&condition.expression, &mut next_placeholder);
    assert_eq!(sql, "id > $1 AND name = $2");
}
#[test]
fn or_condition_works() {
    let condition = TestUser::id.gt(10).or(TestUser::name.eq("Fakhir"));
    let mut next_placeholder = 1;
    let sql = compile_expression(&condition.expression, &mut next_placeholder);
    assert_eq!(sql, "id > $1 OR name = $2");
}
#[test]
fn order_by_asc_works() {
    let query = TestUser::find().order_by(TestUser::name.asc());
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT id, name FROM users ORDER BY name ASC");
}

#[test]
fn order_by_desc_works() {
    let query = TestUser::find().order_by(TestUser::id.desc());
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT id, name FROM users ORDER BY id DESC");
}
#[test]
fn limit_works() {
    let query = TestUser::find().take(20);
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT id, name FROM users LIMIT 20");
}

#[test]
fn order_by_with_limit_works() {
    let query = TestUser::find().order_by(TestUser::name.asc()).take(20);
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT id, name FROM users ORDER BY name ASC LIMIT 20");
}

#[test]
fn offset_works() {
    let query = TestUser::find().skip(40);
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT id, name FROM users OFFSET 40");
}

#[test]
fn limit_with_offset_works() {
    let query = TestUser::find().take(20).skip(40);
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT id, name FROM users LIMIT 20 OFFSET 40");
}

#[test]
fn order_by_limit_offset_works() {
    let query = TestUser::find()
        .order_by(TestUser::id.asc())
        .take(20)
        .skip(40);

    let sql = query.build_sql();
    assert_eq!(
        sql,
        "SELECT id, name FROM users ORDER BY id ASC LIMIT 20 OFFSET 40"
    );
}
#[test]
fn distinct_works() {
    let query = TestUser::find().distinct();
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT DISTINCT id, name FROM users");
}

#[test]
fn distinct_with_order_by_limit_offset_works() {
    let query = TestUser::find()
        .distinct()
        .order_by(TestUser::name.asc())
        .take(20)
        .skip(40);

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT DISTINCT id, name FROM users ORDER BY name ASC LIMIT 20 OFFSET 40"
    );
}

#[test]
fn group_by_works() {
    let query = TestUser::find().group_by(TestUser::name.column());
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT id, name FROM users GROUP BY name");
}
#[test]
fn group_by_with_order_by_limit_offset_works() {
    let query = TestUser::find()
        .group_by(TestUser::name.column())
        .order_by(TestUser::name.asc())
        .take(20)
        .skip(40);

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users GROUP BY name ORDER BY name ASC LIMIT 20 OFFSET 40"
    );
}
#[test]
fn having_works() {
    let query = TestUser::find()
        .group_by(TestUser::name.column())
        .having(TestUser::id.gt(10));
    let sql = query.build_sql();
    assert_eq!(
        sql,
        "SELECT id, name FROM users GROUP BY name HAVING id > $1"
    );
}
#[test]
fn where_and_having_work_together() {
    let query = TestUser::find()
        .where_(TestUser::id.gt(5))
        .group_by(TestUser::name.column())
        .having(TestUser::id.gt(10));
    let sql = query.build_sql();
    assert_eq!(
        sql,
        "SELECT id, name FROM users WHERE id > $1 GROUP BY name HAVING id > $2"
    );
}
#[test]
fn where_and_having_collect_bind_values_in_order() {
    let query = TestUser::find()
        .where_(TestUser::id.gt(5))
        .group_by(TestUser::name.column())
        .having(TestUser::id.gt(10));
    let mut values = Vec::new();
    if let Some(expression) = &query.statement.where_clause {
        collect_bind_values(expression, &mut values);
    }
    if let Some(expression) = &query.statement.having {
        collect_bind_values(expression, &mut values);
    }
    assert_eq!(values.len(), 2);
    match &values[0] {
        BindValue::I64(value) => assert_eq!(*value, 5),
        _ => panic!("expected first bind value to be i64"),
    }
    match &values[1] {
        BindValue::I64(value) => assert_eq!(*value, 10),
        _ => panic!("expected second bind value to be i64"),
    }
}
#[test]
fn count_select_works() {
    let query = TestUser::find().select(TestUser::id.count());
    let sql = query.build_sql();
    assert_eq!(sql, "SELECT COUNT(id) FROM users");
}
#[test]
fn count_with_group_by_works() {
    let query = TestUser::find()
        .select(TestUser::name.select())
        .select(TestUser::id.count())
        .group_by(TestUser::name.column());

    let sql = query.build_sql();
    assert_eq!(sql, "SELECT name, COUNT(id) FROM users GROUP BY name");
}
#[test]
fn count_with_group_by_and_having_works() {
    let query = TestUser::find()
        .select(TestUser::name.select())
        .select(TestUser::id.count())
        .group_by(TestUser::name.column())
        .having(TestUser::id.count().gt(1));

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT name, COUNT(id) FROM users GROUP BY name HAVING COUNT(id) > $1"
    );
}
#[test]
fn aggregate_having_collect_bind_value_works() {
    let query = TestUser::find()
        .select(TestUser::name.select())
        .select(TestUser::id.count())
        .group_by(TestUser::name.column())
        .having(TestUser::id.count().gt(1));

    let mut values = Vec::new();

    if let Some(expression) = &query.statement.having {
        collect_bind_values(expression, &mut values);
    }

    assert_eq!(values.len(), 1);

    match &values[0] {
        BindValue::I64(value) => assert_eq!(*value, 1),
        _ => panic!("expected aggregate HAVING bind value to be i64"),
    }
}
#[test]
fn sum_select_works() {
    let query = TestUser::find().select(TestUser::id.sum());
    assert_eq!(query.build_sql(), "SELECT SUM(id) FROM users");
}
#[test]
fn sum_with_where_works() {
    let query = TestUser::find()
        .where_(TestUser::name.eq("Fakhir"))
        .select(TestUser::id.sum());

    assert_eq!(
        query.build_sql(),
        "SELECT SUM(id) FROM users WHERE name = $1"
    );
}
#[test]
fn sum_with_group_by_and_having_works() {
    let query = TestUser::find()
        .select(TestUser::name.select())
        .select(TestUser::id.sum())
        .group_by(TestUser::name.column())
        .having(TestUser::id.sum().gt(2));

    assert_eq!(
        query.build_sql(),
        "SELECT name, SUM(id) FROM users GROUP BY name HAVING SUM(id) > $1"
    );
}
#[test]
fn avg_select_works() {
    let query = TestUser::find().select(TestUser::id.avg());

    assert_eq!(query.build_sql(), "SELECT AVG(id) FROM users");
}
#[test]
fn avg_with_where_works() {
    let query = TestUser::find()
        .where_(TestUser::name.eq("Fakhir"))
        .select(TestUser::id.avg());

    assert_eq!(
        query.build_sql(),
        "SELECT AVG(id) FROM users WHERE name = $1"
    );
}
#[test]
fn avg_with_group_by_works() {
    let query = TestUser::find()
        .select(TestUser::name.select())
        .select(TestUser::id.avg())
        .group_by(TestUser::name.column());

    assert_eq!(
        query.build_sql(),
        "SELECT name, AVG(id) FROM users GROUP BY name"
    );
}
#[test]
fn avg_with_group_by_and_having_works() {
    let query = TestUser::find()
        .select(TestUser::name.select())
        .select(TestUser::id.avg())
        .group_by(TestUser::name.column())
        .having(TestUser::id.avg().gt(2));

    assert_eq!(
        query.build_sql(),
        "SELECT name, AVG(id) FROM users GROUP BY name HAVING AVG(id) > $1"
    );
}

#[test]
fn min_select_works() {
    let query = TestUser::find().select(TestUser::id.min());

    assert_eq!(query.build_sql(), "SELECT MIN(id) FROM users");
}

#[test]
fn max_select_works() {
    let query = TestUser::find().select(TestUser::id.max());

    assert_eq!(query.build_sql(), "SELECT MAX(id) FROM users");
}
#[test]
fn min_with_group_by_works() {
    let query = TestUser::find()
        .select(TestUser::name.select())
        .select(TestUser::id.min())
        .group_by(TestUser::name.column());

    assert_eq!(
        query.build_sql(),
        "SELECT name, MIN(id) FROM users GROUP BY name"
    );
}

#[test]
fn max_with_group_by_works() {
    let query = TestUser::find()
        .select(TestUser::name.select())
        .select(TestUser::id.max())
        .group_by(TestUser::name.column());

    assert_eq!(
        query.build_sql(),
        "SELECT name, MAX(id) FROM users GROUP BY name"
    );
}

#[test]
fn min_with_group_by_and_having_works() {
    let query = TestUser::find()
        .select(TestUser::name.select())
        .select(TestUser::id.min())
        .group_by(TestUser::name.column())
        .having(TestUser::id.min().gt(1));

    assert_eq!(
        query.build_sql(),
        "SELECT name, MIN(id) FROM users GROUP BY name HAVING MIN(id) > $1"
    );
}

#[test]
fn max_with_group_by_and_having_works() {
    let query = TestUser::find()
        .select(TestUser::name.select())
        .select(TestUser::id.max())
        .group_by(TestUser::name.column())
        .having(TestUser::id.max().gt(1));

    assert_eq!(
        query.build_sql(),
        "SELECT name, MAX(id) FROM users GROUP BY name HAVING MAX(id) > $1"
    );
}
#[test]
fn inner_join_works() {
    let query = TestUser::find().inner_join(TestUser::posts);

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users INNER JOIN posts ON users.id = posts.user_id"
    );
}
#[test]
fn left_join_works() {
    let query = TestUser::find().left_join(TestPost::id.eq_column(TestUser::id));

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users LEFT JOIN posts ON posts.id = users.id"
    );
}

#[test]
fn right_join_works() {
    let query = TestUser::find().right_join(TestPost::id.eq_column(TestUser::id));

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users RIGHT JOIN posts ON posts.id = users.id"
    );
}

#[test]
fn full_join_works() {
    let query = TestUser::find().full_join(TestPost::id.eq_column(TestUser::id));

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users FULL JOIN posts ON posts.id = users.id"
    );
}
#[test]
fn relation_inner_join_works() {
    let query = TestUser::find().inner_join(TestUser::posts);

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users INNER JOIN posts ON users.id = posts.user_id"
    );
}
#[test]
fn relation_left_join_works() {
    let query = TestUser::find().left_join(TestUser::posts);

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users LEFT JOIN posts ON users.id = posts.user_id"
    );
}

#[test]
fn relation_right_join_works() {
    let query = TestUser::find().right_join(TestUser::posts);

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users RIGHT JOIN posts ON users.id = posts.user_id"
    );
}

#[test]
fn relation_full_join_works() {
    let query = TestUser::find().full_join(TestUser::posts);

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users FULL JOIN posts ON users.id = posts.user_id"
    );
}
#[test]
fn multiple_different_joins_work() {
    let query = TestUser::find()
        .inner_join(TestUser::posts)
        .left_join(TestUser::posts)
        .right_join(TestUser::posts)
        .full_join(TestUser::posts);

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users \
         INNER JOIN posts ON users.id = posts.user_id \
         LEFT JOIN posts ON users.id = posts.user_id \
         RIGHT JOIN posts ON users.id = posts.user_id \
         FULL JOIN posts ON users.id = posts.user_id"
    );
}

#[test]
fn multiple_same_joins_work() {
    let query = TestUser::find()
        .inner_join(TestUser::posts)
        .inner_join(TestUser::posts)
        .inner_join(TestUser::posts);

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users \
         INNER JOIN posts ON users.id = posts.user_id \
         INNER JOIN posts ON users.id = posts.user_id \
         INNER JOIN posts ON users.id = posts.user_id"
    );
}
#[test]
fn multiple_different_relation_joins_work() {
    let query = TestUser::find()
        .inner_join(TestUser::posts)
        .left_join(TestPost::comments);

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users \
         INNER JOIN posts ON users.id = posts.user_id \
         LEFT JOIN comments ON posts.id = comments.post_id"
    );
}
#[test]
fn join_with_where_works() {
    let query = TestUser::find()
        .inner_join(TestUser::posts)
        .where_(TestUser::name.eq("Fakhir"));

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users \
         INNER JOIN posts ON users.id = posts.user_id \
         WHERE name = $1"
    );
}
#[test]
fn join_with_order_by_works() {
    let query = TestUser::find()
        .inner_join(TestUser::posts)
        .order_by(TestUser::name.asc());

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users \
         INNER JOIN posts ON users.id = posts.user_id \
         ORDER BY name ASC"
    );
}
#[test]
fn join_with_limit_and_offset_works() {
    let query = TestUser::find()
        .inner_join(TestUser::posts)
        .take(10)
        .skip(5);

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users \
         INNER JOIN posts ON users.id = posts.user_id \
         LIMIT 10 OFFSET 5"
    );
}
#[test]
fn join_with_group_by_works() {
    let query = TestUser::find()
        .inner_join(TestUser::posts)
        .group_by(TestUser::name.column());

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users \
         INNER JOIN posts ON users.id = posts.user_id \
         GROUP BY name"
    );
}
#[test]
fn complex_join_query_works() {
    let query = TestUser::find()
        .inner_join(TestUser::posts)
        .where_(TestUser::name.eq("Fakhir"))
        .group_by(TestUser::name.column())
        .order_by(TestUser::name.asc())
        .take(10)
        .skip(5);

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users \
         INNER JOIN posts ON users.id = posts.user_id \
         WHERE name = $1 \
         GROUP BY name \
         ORDER BY name ASC \
         LIMIT 10 OFFSET 5"
    );
}
#[test]
fn cross_join_works() {
    let query = TestUser::find().cross_join(TestPost::TABLE);

    let sql = query.build_sql();

    assert_eq!(sql, "SELECT id, name FROM users CROSS JOIN posts");
}
#[test]
fn where_in_subquery_works() {
    let subquery = TestUser::find().select(TestUser::id.select());

    let query = TestUser::find().where_(TestUser::id.in_subquery(subquery));

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users \
         WHERE id IN (SELECT id FROM users)"
    );
}
#[test]
fn complex_subquery_works() {
    let subquery = TestUser::find()
        .select(TestUser::id.select())
        .where_(TestUser::name.eq("Fakhir"))
        .group_by(TestUser::id.column())
        .having(TestUser::name.eq("Fakhir"))
        .order_by(TestUser::id.asc())
        .take(10);

    let query = TestUser::find().where_(TestUser::id.in_subquery(subquery));

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users \
         WHERE id IN (SELECT id FROM users \
         WHERE name = $1 \
         GROUP BY id \
         HAVING name = $2 \
         ORDER BY id ASC \
         LIMIT 10)"
    );
}
#[test]
fn with_relation_works() {
    let query = TestUser::find().with(TestUser::posts);

    assert_eq!(query.statement.relations.len(), 1);

    let relation = &query.statement.relations[0];

    assert_eq!(relation.to_table, "posts");
    assert_eq!(relation.to_column.name(), "user_id");
}
#[test]
fn join_with_having_works() {
    let query = TestUser::find()
        .inner_join(TestUser::posts)
        .select(TestUser::name.select())
        .select(TestUser::id.count())
        .group_by(TestUser::name.column())
        .having(TestUser::id.count().gt(2));

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT name, COUNT(id) FROM users \
         INNER JOIN posts ON users.id = posts.user_id \
         GROUP BY name \
         HAVING COUNT(id) > $1"
    );
}

#[test]
fn join_with_where_and_having_works() {
    let query = TestUser::find()
        .inner_join(TestUser::posts)
        .where_(TestUser::name.eq("Fakhir"))
        .select(TestUser::name.select())
        .select(TestUser::id.count())
        .group_by(TestUser::name.column())
        .having(TestUser::id.count().gt(2));

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT name, COUNT(id) FROM users \
         INNER JOIN posts ON users.id = posts.user_id \
         WHERE name = $1 \
         GROUP BY name \
         HAVING COUNT(id) > $2"
    );
}

#[test]
fn multiple_relation_joins_with_where_work() {
    let query = TestUser::find()
        .inner_join(TestUser::posts)
        .left_join(TestPost::comments)
        .where_(TestUser::name.eq("Fakhir"));

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT id, name FROM users \
         INNER JOIN posts ON users.id = posts.user_id \
         LEFT JOIN comments ON posts.id = comments.post_id \
         WHERE name = $1"
    );
}

#[test]
fn join_with_distinct_order_limit_offset_works() {
    let query = TestUser::find()
        .distinct()
        .inner_join(TestUser::posts)
        .order_by(TestUser::name.asc())
        .take(10)
        .skip(5);

    let sql = query.build_sql();

    assert_eq!(
        sql,
        "SELECT DISTINCT id, name FROM users \
         INNER JOIN posts ON users.id = posts.user_id \
         ORDER BY name ASC \
         LIMIT 10 OFFSET 5"
    );
}
#[test]
fn multiple_with_relations_work() {
    let query = TestUser::find().with(TestUser::posts);

    assert_eq!(query.statement.relations.len(), 1);

    let relation = &query.statement.relations[0];

    assert_eq!(relation.to_table, "posts");
}
#[test]
fn nested_relation_metadata_works() {
    let query = TestPost::find().with(TestPost::comments);

    assert_eq!(query.statement.relations.len(), 1);

    let relation = &query.statement.relations[0];

    assert_eq!(relation.to_table, "comments");
    assert_eq!(relation.to_column.name(), "post_id");
}
#[test]
fn in_list_expression_works() {
    let expression = crate::query::expression::Expression::Binary {
        left: Box::new(crate::query::expression::Expression::Column(
            TestPost::user_id.column(),
        )),
        operator: crate::query::expression::BinaryOperator::In,
        right: Box::new(crate::query::expression::Expression::List(vec![
            crate::query::expression::Expression::Value(crate::value::BindValue::I64(1)),
            crate::query::expression::Expression::Value(crate::value::BindValue::I64(2)),
            crate::query::expression::Expression::Value(crate::value::BindValue::I64(3)),
        ])),
    };

    let mut index = 1;

    let sql = crate::sql::compile_expression(&expression, &mut index);

    assert_eq!(sql, "user_id IN ($1, $2, $3)");
    assert_eq!(index, 4);
}
#[test]
fn relation_foreign_key_in_works() {
    let relation = TestUser::posts.info();

    let expression = relation.foreign_key_in(vec![
        crate::value::BindValue::I64(1),
        crate::value::BindValue::I64(2),
        crate::value::BindValue::I64(3),
    ]);

    let mut index = 1;

    let sql = crate::sql::compile_expression(&expression, &mut index);

    assert_eq!(sql, "posts.user_id IN ($1, $2, $3)");
    assert_eq!(index, 4);
}
#[test]
fn relation_foreign_key_in_collects_bind_values() {
    let relation = TestUser::posts.info();

    let expression = relation.foreign_key_in(vec![
        crate::value::BindValue::I64(10),
        crate::value::BindValue::I64(20),
        crate::value::BindValue::I64(30),
    ]);

    let mut values = Vec::new();

    crate::sql::collect_bind_values(&expression, &mut values);

    assert_eq!(values.len(), 3);

    match &values[0] {
        crate::value::BindValue::I64(value) => assert_eq!(*value, 10),
        _ => panic!("expected I64"),
    }

    match &values[1] {
        crate::value::BindValue::I64(value) => assert_eq!(*value, 20),
        _ => panic!("expected I64"),
    }

    match &values[2] {
        crate::value::BindValue::I64(value) => assert_eq!(*value, 30),
        _ => panic!("expected I64"),
    }
}
#[test]
fn relation_target_query_is_generic() {
    let query = TestUser::posts.target_query();

    let sql = query.build_sql();

    assert_eq!(sql, "SELECT id, title, user_id FROM posts");
}
#[test]
fn relation_target_query_applies_filter() {
    let relation = TestUser::posts.info();

    let query = TestUser::posts.target_query().apply_relation_filter(
        &relation,
        vec![
            crate::value::BindValue::I64(10),
            crate::value::BindValue::I64(20),
            crate::value::BindValue::I64(30),
        ],
    );

    assert_eq!(
        query.build_sql(),
        "SELECT id, title, user_id FROM posts WHERE posts.user_id IN ($1, $2, $3)"
    );
}
#[test]
fn relation_target_query_preserves_existing_filter() {
    let relation = TestUser::posts.info();

    let query = TestUser::posts
        .target_query()
        .where_(TestPost::title.eq("Hello"))
        .apply_relation_filter(
            &relation,
            vec![
                crate::value::BindValue::I64(10),
                crate::value::BindValue::I64(20),
            ],
        );

    assert_eq!(
        query.build_sql(),
        "SELECT id, title, user_id FROM posts WHERE title = $1 AND posts.user_id IN ($2, $3)"
    );
}
#[test]
fn query_compile_returns_sql_and_binds() {
    let query = TestUser::find().where_(TestUser::name.eq("Fakhir"));

    let compiled = query.compile();

    assert_eq!(compiled.sql, "SELECT id, name FROM users WHERE name = $1");

    assert_eq!(compiled.binds.len(), 1);
}
#[test]
fn count_sql_works() {
    let query = TestUser::find();

    assert_eq!(query.build_count_sql(), "SELECT COUNT(*) FROM users");
}
#[test]
fn count_sql_with_where_works() {
    let query = TestUser::find().where_(TestUser::name.eq("Fakhir"));

    assert_eq!(
        query.build_count_sql(),
        "SELECT COUNT(*) FROM users WHERE name = $1"
    );
}
#[test]
fn relation_parent_key_values_work() {
    let parents = vec![
        TestUserModel {
            id: 1,
            name: Some("Fakhir".to_string()),
            posts: vec![],
            profile: None,
            roles: vec![
                Arc::new(TestRoleModel {
                    id: 1,
                    name: "Admin".to_string(),
                }),
                Arc::new(TestRoleModel {
                    id: 2,
                    name: "Editor".to_string(),
                }),
            ],
        },
        TestUserModel {
            id: 2,
            name: Some("Ali".to_string()),
            posts: vec![],
            profile: None,
            roles: vec![Arc::new(TestRoleModel {
                id: 2,
                name: "Editor".to_string(),
            })],
        },
        TestUserModel {
            id: 5,
            name: Some("Ahmed".to_string()),
            posts: vec![],
            profile: None,
            roles: vec![], // No roles
        },
    ];

    let values = TestUser::posts.parent_key_values(&parents);

    assert_eq!(values.len(), 3);

    match &values[0] {
        BindValue::I64(value) => assert_eq!(*value, 1),
        _ => panic!("expected I64"),
    }

    match &values[1] {
        BindValue::I64(value) => assert_eq!(*value, 2),
        _ => panic!("expected I64"),
    }

    match &values[2] {
        BindValue::I64(value) => assert_eq!(*value, 5),
        _ => panic!("expected I64"),
    }
}
#[test]
fn many_to_one_relation_works() {
    let relation = TestPost::user;

    assert_eq!(relation.info().to_table, "users");
    assert_eq!(relation.info().to_column.name(), "id");
}
#[test]
fn many_to_one_relation_target_query_works() {
    let query = TestPost::user.target_query();

    assert_eq!(query.build_sql(), "SELECT id, name FROM users");
}
#[test]
fn many_to_one_relation_target_filter_works() {
    let relation = TestPost::user.info();

    let query = TestPost::user
        .target_query()
        .apply_relation_filter(&relation, vec![BindValue::I64(1), BindValue::I64(2)]);

    assert_eq!(
        query.build_sql(),
        "SELECT id, name FROM users WHERE users.id IN ($1, $2)"
    );
}
#[test]
fn one_to_one_relation_target_filter_works() {
    let relation = TestUser::profile.info();

    let query = TestUser::profile
        .target_query()
        .apply_relation_filter(&relation, vec![BindValue::I64(1), BindValue::I64(2)]);

    assert_eq!(
        query.build_sql(),
        "SELECT id, user_id, bio FROM profiles WHERE profiles.user_id IN ($1, $2)"
    );
}
#[test]
fn many_to_one_relation_sql_works() {
    let relation = TestPost::user.info();

    let query = TestPost::user
        .target_query()
        .apply_relation_filter(&relation, vec![BindValue::I64(1), BindValue::I64(2)]);

    assert_eq!(
        query.build_sql(),
        "SELECT id, name FROM users WHERE users.id IN ($1, $2)"
    );
}
#[test]
fn many_to_many_relation_sql_works() {
    let relation = TestUser::roles.info();

    let query = TestUser::roles
        .target_query()
        .apply_relation_filter(&relation, vec![BindValue::I64(1), BindValue::I64(2)]);

    assert_eq!(
        query.build_sql(),
        "SELECT id, name FROM roles WHERE roles.id IN ($1, $2)"
    );
}
#[tokio::test]
async fn user_create_works() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let user = TestUser::create(
        &db,
        TestUserCreate {
            name: "CRUD Test".into(),
        },
    )
    .await
    .unwrap();

    assert!(user.id > 0);
    assert_eq!(user.name.as_deref(), Some("CRUD Test"));
}
#[tokio::test]
async fn user_create_with_null_works() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let user = TestUser::create(&db, TestUserCreateWithNull).await.unwrap();

    assert!(user.id > 0);
    assert_eq!(user.name, None);
}
#[tokio::test]
async fn user_update_works() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let user = TestUser::create(
        &db,
        TestUserCreate {
            name: "Before Update".into(),
        },
    )
    .await
    .unwrap();

    let updated = TestUser::update(
        &db,
        user.id,
        TestUserUpdate {
            name: Some("After Update".into()),
        },
    )
    .await
    .unwrap();

    assert_eq!(updated.id, user.id);
    assert_eq!(updated.name.as_deref(), Some("After Update"));
}

#[tokio::test]
async fn user_update_with_null_works() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let user = TestUser::create(
        &db,
        TestUserCreate {
            name: "Before Null Update".into(),
        },
    )
    .await
    .unwrap();

    assert_eq!(user.name.as_deref(), Some("Before Null Update"));

    let updated = TestUser::update(&db, user.id, TestUserUpdateWithNull)
        .await
        .unwrap();

    assert_eq!(updated.id, user.id);
    assert_eq!(updated.name, None);
}
#[tokio::test]
async fn user_delete_works() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let user = TestUser::create(
        &db,
        TestUserCreate {
            name: "Delete Test".into(),
        },
    )
    .await
    .unwrap();

    let affected = TestUser::delete(&db, user.id).await.unwrap();

    assert_eq!(affected, 1);

    let row = sqlx::query("SELECT id FROM users WHERE id = $1")
        .bind(user.id)
        .fetch_optional(&db)
        .await
        .unwrap();

    assert!(row.is_none());
}

#[tokio::test]
async fn user_create_many_works() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let users = TestUser::create_many(
        &db,
        vec![
            TestUserCreate {
                name: "Create Many 1".into(),
            },
            TestUserCreate {
                name: "Create Many 2".into(),
            },
            TestUserCreate {
                name: "Create Many 3".into(),
            },
        ],
    )
    .await
    .unwrap();

    assert_eq!(users.len(), 3);

    assert!(users[0].id > 0);
    assert!(users[1].id > 0);
    assert!(users[2].id > 0);

    assert_eq!(users[0].name.as_deref(), Some("Create Many 1"));
    assert_eq!(users[1].name.as_deref(), Some("Create Many 2"));
    assert_eq!(users[2].name.as_deref(), Some("Create Many 3"));
}
#[test]
fn user_update_many_sql_works() {
    let condition = TestUser::name.eq("Bulk Update Target");

    let data = TestUserUpdate {
        name: Some("Bulk Updated".into()),
    };

    let columns = data.columns();
    let values = data.values();

    let condition_expression = condition.into_ast();

    let mut next_placeholder = 1;

    let set_clause = columns
        .iter()
        .map(|column| {
            let placeholder = format!("${}", next_placeholder);
            next_placeholder += 1;

            format!("{} = {}", column, placeholder)
        })
        .collect::<Vec<_>>()
        .join(", ");

    let where_clause = crate::sql::compile_expression(&condition_expression, &mut next_placeholder);

    let sql = format!(
        "UPDATE {} SET {} WHERE {}",
        TestUser::TABLE,
        set_clause,
        where_clause
    );

    assert_eq!(sql, "UPDATE users SET name = $1 WHERE name = $2");

    let mut binds = values;

    crate::sql::collect_bind_values(&condition_expression, &mut binds);

    assert_eq!(binds.len(), 2);

    match &binds[0] {
        BindValue::String(value) => {
            assert_eq!(value, "Bulk Updated");
        }
        _ => panic!("Expected string bind"),
    }

    match &binds[1] {
        BindValue::String(value) => {
            assert_eq!(value, "Bulk Update Target");
        }
        _ => panic!("Expected string bind"),
    }
}

#[test]
fn user_delete_many_sql_works() {
    let condition = TestUser::name.eq("Bulk Delete Target");

    let condition_expression = condition.into_ast();

    let mut next_placeholder = 1;

    let where_clause = crate::sql::compile_expression(&condition_expression, &mut next_placeholder);

    let sql = format!("DELETE FROM {} WHERE {}", TestUser::TABLE, where_clause);

    assert_eq!(sql, "DELETE FROM users WHERE name = $1");

    let mut binds = Vec::new();

    crate::sql::collect_bind_values(&condition_expression, &mut binds);

    assert_eq!(binds.len(), 1);

    match &binds[0] {
        BindValue::String(value) => {
            assert_eq!(value, "Bulk Delete Target");
        }
        _ => panic!("Expected string bind"),
    }
}
#[test]
fn user_update_many_bind_order_works() {
    let condition = TestUser::name.eq("Bulk Update Target");

    let data = TestUserUpdate {
        name: Some("Bulk Updated".into()),
    };

    let columns = data.columns();
    let values = data.values();

    let expression = condition.into_ast();

    let mut next_placeholder = 1;

    let set_clause = columns
        .iter()
        .map(|column| {
            let placeholder = format!("${}", next_placeholder);
            next_placeholder += 1;

            format!("{} = {}", column, placeholder)
        })
        .collect::<Vec<_>>()
        .join(", ");

    let where_clause = crate::sql::compile_expression(&expression, &mut next_placeholder);

    assert_eq!(
        format!(
            "UPDATE {} SET {} WHERE {}",
            TestUser::TABLE,
            set_clause,
            where_clause
        ),
        "UPDATE users SET name = $1 WHERE name = $2"
    );

    let mut binds = values;

    crate::sql::collect_bind_values(&expression, &mut binds);

    assert_eq!(binds.len(), 2);

    match &binds[0] {
        BindValue::String(value) => {
            assert_eq!(value, "Bulk Updated");
        }
        _ => panic!("Expected string bind"),
    }

    match &binds[1] {
        BindValue::String(value) => {
            assert_eq!(value, "Bulk Update Target");
        }
        _ => panic!("Expected string bind"),
    }
}
#[test]
fn user_delete_many_bind_order_works() {
    let condition = TestUser::name.eq("Bulk Delete Target");

    let expression = condition.into_ast();

    let mut next_placeholder = 1;

    let where_clause = crate::sql::compile_expression(&expression, &mut next_placeholder);

    assert_eq!(
        format!("DELETE FROM {} WHERE {}", TestUser::TABLE, where_clause),
        "DELETE FROM users WHERE name = $1"
    );

    let mut binds = Vec::new();

    crate::sql::collect_bind_values(&expression, &mut binds);

    assert_eq!(binds.len(), 1);

    match &binds[0] {
        BindValue::String(value) => {
            assert_eq!(value, "Bulk Delete Target");
        }
        _ => panic!("Expected string bind"),
    }
}
#[test]
fn user_update_many_with_and_condition_works() {
    let condition = TestUser::name.eq("Alice").and(TestUser::name.eq("Bob"));

    let data = TestUserUpdate {
        name: Some("Updated".into()),
    };

    let columns = data.columns();
    let expression = condition.into_ast();

    let mut next_placeholder = 1;

    let set_clause = columns
        .iter()
        .map(|column| {
            let placeholder = format!("${}", next_placeholder);
            next_placeholder += 1;

            format!("{} = {}", column, placeholder)
        })
        .collect::<Vec<_>>()
        .join(", ");

    let where_clause = crate::sql::compile_expression(&expression, &mut next_placeholder);

    assert_eq!(
        format!(
            "UPDATE {} SET {} WHERE {}",
            TestUser::TABLE,
            set_clause,
            where_clause
        ),
        "UPDATE users SET name = $1 WHERE name = $2 AND name = $3"
    );
}
#[test]
fn where_in_subquery_collects_bind_values() {
    let subquery = TestUser::find()
        .where_(TestUser::name.eq("Fakhir"))
        .select(TestUser::id.select());

    let query = TestUser::find().where_(TestUser::id.in_subquery(subquery));

    let compiled = query.compile();

    assert_eq!(
        compiled.sql,
        "SELECT id, name FROM users \
         WHERE id IN (SELECT id FROM users WHERE name = $1)"
    );

    assert_eq!(compiled.binds.len(), 1);
}

#[test]
fn where_in_subquery_offsets_placeholders() {
    let subquery = TestUser::find()
        .where_(TestUser::name.eq("Subquery"))
        .select(TestUser::id.select());

    let query = TestUser::find()
        .where_(TestUser::name.eq("Outer"))
        .where_(TestUser::id.in_subquery(subquery));

    let compiled = query.compile();

    assert_eq!(
        compiled.sql,
        "SELECT id, name FROM users \
         WHERE name = $1 AND id IN (SELECT id FROM users WHERE name = $2)"
    );

    assert_eq!(compiled.binds.len(), 2);

    match &compiled.binds[0] {
        BindValue::String(value) => assert_eq!(value, "Outer"),
        _ => panic!("expected outer string bind"),
    }

    match &compiled.binds[1] {
        BindValue::String(value) => assert_eq!(value, "Subquery"),
        _ => panic!("expected subquery string bind"),
    }
}
#[test]
fn multiple_where_conditions_work() {
    let query = TestUser::find()
        .where_(TestUser::name.eq("Outer"))
        .where_(TestUser::id.eq(1));

    let compiled = query.compile();

    assert_eq!(
        compiled.sql,
        "SELECT id, name FROM users \
         WHERE name = $1 AND id = $2"
    );

    assert_eq!(compiled.binds.len(), 2);
}
#[test]
fn qualified_column_select_works() {
    let query = TestUser::find().select(TestUser::id.select());

    let sql = query.build_sql();

    assert_eq!(sql, "SELECT id FROM users");
}
#[tokio::test]
async fn query_all_works_with_transaction() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let mut tx = db.begin().await.unwrap();

    let users = TestUser::find().all(&mut tx).await.unwrap();

    let _ = users;

    tx.rollback().await.unwrap();
}
#[tokio::test]
async fn create_works_with_transaction() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let mut tx = db.begin().await.unwrap();

    let user = TestUser::create(
        &mut tx,
        TestUserCreate {
            name: "Transaction User".to_string(),
        },
    )
    .await
    .unwrap();

    assert_eq!(user.name, Some("Transaction User".to_string()));

    tx.rollback().await.unwrap();
}
#[tokio::test]
async fn update_works_with_transaction() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let mut tx = db.begin().await.unwrap();

    let user = TestUser::update(
        &mut tx,
        1,
        TestUserUpdate {
            name: Some("Transaction Updated".to_string()),
        },
    )
    .await
    .unwrap();

    assert_eq!(user.name, Some("Transaction Updated".to_string()));

    tx.rollback().await.unwrap();
}
#[tokio::test]
async fn delete_works_with_transaction() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let mut tx = db.begin().await.unwrap();

    let user = TestUser::create(
        &mut tx,
        TestUserCreate {
            name: "Transaction Delete User".to_string(),
        },
    )
    .await
    .unwrap();

    let affected = TestUser::delete(&mut tx, user.id).await.unwrap();

    assert_eq!(affected, 1);

    tx.rollback().await.unwrap();
}
#[tokio::test]
async fn update_many_works_with_transaction() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let mut tx = db.begin().await.unwrap();

    let user = TestUser::create(
        &mut tx,
        TestUserCreate {
            name: "Transaction Update Many User".to_string(),
        },
    )
    .await
    .unwrap();

    let affected = TestUser::update_many(
        &mut tx,
        TestUser::id.eq(user.id),
        TestUserUpdate {
            name: Some("Transaction Update Many Updated".to_string()),
        },
    )
    .await
    .unwrap();

    assert_eq!(affected, 1);

    tx.rollback().await.unwrap();
}
#[tokio::test]
async fn delete_many_works_with_transaction() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let mut tx = db.begin().await.unwrap();

    let user = TestUser::create(
        &mut tx,
        TestUserCreate {
            name: "Transaction Delete Many User".to_string(),
        },
    )
    .await
    .unwrap();

    let affected = TestUser::delete_many(&mut tx, TestUser::id.eq(user.id))
        .await
        .unwrap();

    assert_eq!(affected, 1);

    tx.rollback().await.unwrap();
}
#[tokio::test]
async fn create_many_works_with_transaction() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let mut tx = db.begin().await.unwrap();

    let users = TestUser::create_many(
        &mut tx,
        vec![
            TestUserCreate {
                name: "Transaction Create Many 1".to_string(),
            },
            TestUserCreate {
                name: "Transaction Create Many 2".to_string(),
            },
            TestUserCreate {
                name: "Transaction Create Many 3".to_string(),
            },
        ],
    )
    .await
    .unwrap();

    assert_eq!(users.len(), 3);

    assert_eq!(users[0].name.as_deref(), Some("Transaction Create Many 1"));
    assert_eq!(users[1].name.as_deref(), Some("Transaction Create Many 2"));
    assert_eq!(users[2].name.as_deref(), Some("Transaction Create Many 3"));

    tx.rollback().await.unwrap();
}

#[test]
fn bind_value_variants_are_collected_correctly() {
    let date_time =
        chrono::NaiveDateTime::parse_from_str("2026-01-15 12:30:45", "%Y-%m-%d %H:%M:%S").unwrap();

    let decimal = rust_decimal::Decimal::new(12345, 2);

    let json = serde_json::json!({
        "name": "Fakhir",
        "active": true
    });

    let expression = crate::query::expression::Expression::List(vec![
        crate::query::expression::Expression::Value(BindValue::String("Fakhir".to_string())),
        crate::query::expression::Expression::Value(BindValue::I64(42)),
        crate::query::expression::Expression::Value(BindValue::Boolean(true)),
        crate::query::expression::Expression::Value(BindValue::F64(3.25)),
        crate::query::expression::Expression::Value(BindValue::DateTime(date_time)),
        crate::query::expression::Expression::Value(BindValue::Decimal(decimal)),
        crate::query::expression::Expression::Value(BindValue::Json(json.clone())),
    ]);

    let mut values = Vec::new();

    crate::sql::collect_bind_values(&expression, &mut values);

    assert_eq!(values.len(), 7);

    match &values[0] {
        BindValue::String(value) => assert_eq!(value, "Fakhir"),
        _ => panic!("expected String"),
    }

    match &values[1] {
        BindValue::I64(value) => assert_eq!(*value, 42),
        _ => panic!("expected I64"),
    }

    match &values[2] {
        BindValue::Boolean(value) => assert!(*value),
        _ => panic!("expected Boolean"),
    }

    match &values[3] {
        BindValue::F64(value) => assert_eq!(*value, 3.25),
        _ => panic!("expected F64"),
    }

    match &values[4] {
        BindValue::DateTime(value) => assert_eq!(*value, date_time),
        _ => panic!("expected DateTime"),
    }

    match &values[5] {
        BindValue::Decimal(value) => assert_eq!(*value, decimal),
        _ => panic!("expected Decimal"),
    }

    match &values[6] {
        BindValue::Json(value) => assert_eq!(value, &json),
        _ => panic!("expected Json"),
    }
}

#[test]
fn is_null_expression_compiles_without_bind() {
    let condition = TestUser::name.is_null();

    let sql = crate::sql::compile_expression(&condition.expression, &mut 1);

    assert_eq!(sql, "name IS NULL");

    let mut values = Vec::new();

    crate::sql::collect_bind_values(&condition.expression, &mut values);

    assert!(values.is_empty());
}

#[test]
fn is_not_null_expression_compiles_without_bind() {
    let condition = TestUser::name.is_not_null();

    let sql = crate::sql::compile_expression(&condition.expression, &mut 1);

    assert_eq!(sql, "name IS NOT NULL");

    let mut values = Vec::new();

    crate::sql::collect_bind_values(&condition.expression, &mut values);

    assert!(values.is_empty());
}
#[tokio::test]
async fn user_create_many_with_null_works() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let users = TestUser::create_many(
        &db,
        vec![
            TestUserCreateNullable { name: None },
            TestUserCreateNullable {
                name: Some("Fakhir".into()),
            },
            TestUserCreateNullable { name: None },
        ],
    )
    .await
    .unwrap();

    assert_eq!(users.len(), 3);

    assert!(users.iter().all(|user| user.id > 0));

    assert_eq!(users[0].name, None);
    assert_eq!(users[1].name.as_deref(), Some("Fakhir"));
    assert_eq!(users[2].name, None);
}
#[tokio::test]
async fn update_many_with_null_works() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let mut tx = db.begin().await.unwrap();

    let user = TestUser::create(
        &mut tx,
        TestUserCreate {
            name: "Update Many Null User".to_string(),
        },
    )
    .await
    .unwrap();

    let affected = TestUser::update_many(&mut tx, TestUser::id.eq(user.id), TestUserUpdateWithNull)
        .await
        .unwrap();

    assert_eq!(affected, 1);

    let row = sqlx::query("SELECT name FROM users WHERE id = $1")
        .bind(user.id)
        .fetch_optional(&mut *tx)
        .await
        .unwrap()
        .unwrap();

    let name: Option<String> = sqlx::Row::try_get(&row, "name").unwrap();

    assert_eq!(name, None);

    tx.rollback().await.unwrap();
}
#[tokio::test]
async fn user_create_many_with_mixed_null_works() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let mut tx = db.begin().await.unwrap();

    let users = TestUser::create_many(
        &mut tx,
        vec![
            TestUserCreateNullable {
                name: Some("First".into()),
            },
            TestUserCreateNullable { name: None }, // NULL
            TestUserCreateNullable {
                name: Some("Third".into()),
            },
        ],
    )
    .await
    .unwrap();

    assert_eq!(users.len(), 3);
    assert_eq!(users[0].name.as_deref(), Some("First"));
    assert_eq!(users[1].name, None); // NULL inserted
    assert_eq!(users[2].name.as_deref(), Some("Third"));

    tx.rollback().await.unwrap();
}

#[tokio::test]
async fn update_many_with_mixed_null_works() {
    let db = sqlx::PgPool::connect("postgres://postgres:admin@localhost/zyvor-orm")
        .await
        .unwrap();

    let mut tx = db.begin().await.unwrap();

    let users = TestUser::create_many(
        &mut tx,
        vec![
            TestUserCreate {
                name: "Keep".into(),
            },
            TestUserCreate {
                name: "Nullify".into(),
            },
            TestUserCreate {
                name: "Keep".into(),
            },
        ],
    )
    .await
    .unwrap();

    let affected = TestUser::update_many(
        &mut tx,
        TestUser::name.eq("Nullify"),
        TestUserUpdateWithNull, // Set name to NULL
    )
    .await
    .unwrap();

    assert_eq!(affected, 1);

    // one() ki jagah all() + into_iter().next() use karo
    let results = TestUser::find()
        .where_(TestUser::id.eq(users[1].id))
        .all(&mut tx)
        .await
        .unwrap();

    let updated = results.into_iter().next().expect("row should exist");
    assert_eq!(updated.name, None); // NULL updated

    tx.rollback().await.unwrap();
}
#[test]
fn insert_with_null_and_values_preserves_order() {
    // Test: 3 fields — name (NULL), age (25), email ("test")
    // Expected: SQL has NULL literal for name, placeholders $1, $2 for age, email
    // Binds should be [25, "test"] in that order

    let _columns: &[&str] = &["name", "age", "email"];
    let values = [
        BindValue::Null,
        BindValue::I64(25),
        BindValue::String("test@example.com".into()),
    ];

    // SQL generation simulate karo
    let mut sql = String::from("INSERT INTO users (name, age, email) VALUES (");
    let mut bind_index = 1;
    let mut binds = Vec::new();

    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            sql.push_str(", ");
        }
        match value {
            BindValue::Null => {
                sql.push_str("NULL");
            }
            _ => {
                sql.push_str(&format!("${}", bind_index));
                bind_index += 1;
                binds.push(value.clone());
            }
        }
    }
    sql.push(')');

    assert_eq!(
        sql,
        "INSERT INTO users (name, age, email) VALUES (NULL, $1, $2)"
    );
    assert_eq!(binds.len(), 2);

    match &binds[0] {
        BindValue::I64(v) => assert_eq!(*v, 25),
        _ => panic!("expected I64(25)"),
    }
    match &binds[1] {
        BindValue::String(v) => assert_eq!(v, "test@example.com"),
        _ => panic!("expected String"),
    }
}
#[tokio::test]
async fn test_nested_with_loading() {
    use crate::query::builder::Query;
    use crate::tests::models::{TestPost, TestUser};

    let db_url = "postgres://postgres:admin@localhost/zyvor-orm";

    let pool = sqlx::PgPool::connect(db_url)
        .await
        .expect("Failed to connect to test database");

    // Use UNIQUE high IDs to avoid collision with other tests
    // DO NOT delete existing data!
    sqlx::raw_sql(
        "INSERT INTO users (id, name) VALUES (9001, 'NestedAlice'), (9002, 'NestedBob') ON CONFLICT (id) DO NOTHING;
         INSERT INTO posts (id, title, user_id) VALUES (9010, 'NestedPostA', 9001), (9011, 'NestedPostB', 9001), (9012, 'NestedPostC', 9002) ON CONFLICT (id) DO NOTHING;
         INSERT INTO comments (id, body, post_id) VALUES (9100, 'NestedComment1', 9010), (9101, 'NestedComment2', 9010), (9102, 'NestedComment3', 9011) ON CONFLICT (id) DO NOTHING;"
    )
    .execute(&pool)
    .await
    .expect("Failed to seed nested test data");

    // Query only our isolated test data
    let users = Query::<TestUser>::new()
        .where_(TestUser::id.gte(9001))
        .with_nested(TestUser::posts, |q| q.with(TestPost::comments))
        .all(&pool)
        .await
        .expect("Nested with query failed");

    assert_eq!(users.len(), 2, "Should load 2 nested test users");

    let alice = users
        .iter()
        .find(|u| u.id == 9001)
        .expect("NestedAlice not found");
    assert_eq!(alice.posts.len(), 2, "NestedAlice should have 2 posts");

    let post_a = alice
        .posts
        .iter()
        .find(|p| p.id == 9010)
        .expect("NestedPostA not found");
    assert_eq!(
        post_a.comments.len(),
        2,
        "NestedPostA should have 2 comments"
    );

    let bob = users
        .iter()
        .find(|u| u.id == 9002)
        .expect("NestedBob not found");
    assert_eq!(bob.posts.len(), 1, "NestedBob should have 1 post");

    // Cleanup ONLY our test data
    sqlx::raw_sql(
        "DELETE FROM comments WHERE id >= 9100;
         DELETE FROM posts WHERE id >= 9010;
         DELETE FROM users WHERE id >= 9001;",
    )
    .execute(&pool)
    .await
    .ok();

    println!("✅ Nested .with_nested() verified end-to-end!");
}
